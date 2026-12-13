//! `thermal-engine`: Multi-rate `timerfd` + `epoll` + `inotify` + `AF_NETLINK`
//! thermal runtime coordinator for POCO F7 (`onyx`, SM8735) on ColorOS 17.

pub mod algos;
pub mod scene;

use std::collections::HashMap;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use thermal_config::ConfigRepository;
use thermal_ffi::{set_system_property, tlog_info};
use thermal_sysfs::{
    drain_thermal_uevent, open_thermal_uevent_netlink_fd, CoolingManager, SensorManager,
};
use thermal_types::{
    CoolingDevice, CoolingType, PowerMode, SconfigId, Temperature, TemperatureThreshold,
    TemperatureType, ThermalProfile,
};

use crate::algos::{
    BoostController, ChronoState, MonitorState, PidState, SicState, StepWiseState,
};
use crate::scene::ColorOsSceneManager;

pub type HalEventCallback = Box<dyn Fn(&[Temperature], &[CoolingDevice]) + Send + Sync + 'static>;

/// Shared state protected by mutex so Binder AIDL threads (`getTemperatures`,
/// `getCoolingDevices`, `getTemperatureThresholds`, `forecastSkinTemperature`,
/// `dumpsys`) and the `epoll`/`timerfd` control loop share one consistent view.
pub struct EngineCore {
    pub repo: ConfigRepository,
    pub sensors: SensorManager,
    pub cooling: CoolingManager,
    pub scene: ColorOsSceneManager,
    pub active_profile_name: String,

    monitor_states: Vec<MonitorState>,
    ss_states: Vec<StepWiseState>,
    pid_states: Vec<PidState>,
    sic_states: Vec<SicState>,
    /// Persistent chrono rules keyed by rule name across `sconfig` switches.
    chrono_states: HashMap<String, ChronoState>,
    boost: BoostController,

    start_instant: Instant,
    last_virtual_refresh_ms: u64,
    last_scene_check_ms: u64,
    tick_count: u64,
}

impl EngineCore {
    pub fn initialize() -> Self {
        let start_instant = Instant::now();
        let repo = ConfigRepository::load_from_device();
        let mut sensors = SensorManager::discover();
        let mut cooling = CoolingManager::discover(&repo.cooling_specs, &sensors);

        // Immediately clear any stale throttling left over from previous daemons
        cooling.restore_all_defaults();

        let mut scene = ColorOsSceneManager::new();
        let (init_sc, init_pm) = scene
            .refresh(true)
            .unwrap_or((SconfigId::NORMAL, PowerMode::Balanced));

        let mut core = Self {
            repo,
            sensors,
            cooling,
            scene,
            active_profile_name: String::new(),
            monitor_states: Vec::new(),
            ss_states: Vec::new(),
            pid_states: Vec::new(),
            sic_states: Vec::new(),
            chrono_states: HashMap::new(),
            boost: BoostController::default(),
            start_instant,
            last_virtual_refresh_ms: 0,
            last_scene_check_ms: 0,
            tick_count: 0,
        };

        core.apply_sconfig_switch(init_sc, init_pm, 0);
        let _ = set_system_property("vendor.thermal-engine.completed", "1");
        core
    }

    #[inline]
    pub fn now_ms(&self) -> u64 {
        self.start_instant.elapsed().as_millis() as u64
    }

    /// Hot-switches to a new `(SconfigId, PowerMode)` profile, releasing non-persistent
    /// votes, retaining active `ChronoState` countdowns, and fast-forwarding `SS` rules.
    pub fn apply_sconfig_switch(&mut self, sc: SconfigId, pm: PowerMode, now_ms: u64) {
        let prof: ThermalProfile = self.repo.load_profile_for_sconfig(sc.0, pm);
        tlog_info!(
            "Switching thermal profile -> sconfig={} ({}) mode={} file={} [mon={} ss={} pid={} sic={} chrono={}]",
            sc.0,
            sc.label(),
            pm.as_str(),
            prof.source_name,
            prof.monitor_rules.len(),
            prof.ss_rules.len(),
            prof.pid_rules.len(),
            prof.sic_rules.len(),
            prof.chrono_rules.len(),
        );

        self.active_profile_name = prof.source_name.clone();
        self.sensors
            .configure_profile_sensors(&prof.simulated_sensors, &prof.virtual_sensors);
        self.cooling.clear_non_persistent_votes();

        self.monitor_states = prof
            .monitor_rules
            .into_iter()
            .map(|r| MonitorState::new(r, now_ms))
            .collect();
        self.ss_states = prof
            .ss_rules
            .into_iter()
            .map(|r| StepWiseState::new(r, now_ms))
            .collect();
        self.pid_states = prof
            .pid_rules
            .into_iter()
            .map(|r| PidState::new(r, now_ms))
            .collect();
        self.sic_states = prof
            .sic_rules
            .into_iter()
            .map(|r| {
                SicState::new(
                    r,
                    self.scene.charger_temp_mc,
                    self.scene.screen_on,
                    now_ms,
                )
            })
            .collect();

        // Merge persistent chrono rules (`try_move_to_chrono_list` semantics)
        for cr in prof.chrono_rules {
            let replace = match self.chrono_states.get(&cr.name) {
                Some(existing) => !existing.is_active(),
                None => true,
            };
            if replace {
                self.chrono_states
                    .insert(cr.name.clone(), ChronoState::new(cr, now_ms));
            }
        }

        // Immediate initial evaluation with SS fast-forward enabled
        self.evaluate_due_algorithms(now_ms, true);
    }

    pub fn handle_boost_event(&mut self) {
        let now_ms = self.now_ms();
        if let Ok(msg) = fs::read_to_string("/sys/class/thermal/thermal_message/boost") {
            let skin_mc = self.sensors.read_sensor_mc("VIRTUAL-SENSOR0");
            self.boost.handle_boost_message(
                &msg,
                now_ms,
                skin_mc,
                self.scene.power_mode,
                &self.repo.perf_break_configs,
                &mut self.cooling,
            );
        }
    }

    pub fn handle_dynamic_ttj_event(&mut self) {
        if let Ok(s) = fs::read_to_string("/sys/class/thermal/thermal_message/dynamic_tj") {
            if let Ok(v) = s.trim().parse::<i32>() {
                self.cooling.apply_dynamic_ttj(v);
            }
        }
    }

    /// Runs one scheduler cycle: refreshes virtual sensors according to their dynamic
    /// `[MONITOR-SENSOR0]` polling interval, checks ColorOS scene/power-mode changes,
    /// ticks all due algorithms, and returns any changed AIDL temperatures/cdevs.
    pub fn step_cycle(&mut self, force_scene_check: bool) -> (Vec<Temperature>, Vec<CoolingDevice>) {
        let now_ms = self.now_ms();
        self.tick_count += 1;

        // 1. Dynamic virtual/simulated sensor timer check (`[MONITOR-SENSOR0]` scales 1s..10s)
        let virt_poll_ms = self
            .sensors
            .effective_sensor_polling_ms("VIRTUAL-SENSOR0")
            .min(2000) as u64;
        if now_ms.saturating_sub(self.last_virtual_refresh_ms) >= virt_poll_ms {
            self.sensors.refresh_virtual_and_simulated();
            self.last_virtual_refresh_ms = now_ms;
        }

        // 2. ColorOS scene & power-mode reconciliation every 2000ms (or immediately on inotify)
        if force_scene_check || now_ms.saturating_sub(self.last_scene_check_ms) >= 2000 {
            let prev_chg_temp = self.scene.charger_temp_mc;
            let prev_screen = self.scene.screen_on;
            if let Some((new_sc, new_pm)) = self.scene.refresh(false) {
                self.apply_sconfig_switch(new_sc, new_pm, now_ms);
            } else if self.scene.charger_temp_mc != prev_chg_temp
                || self.scene.screen_on != prev_screen
            {
                for sic in &mut self.sic_states {
                    sic.recompute_headroom_bounds(
                        self.scene.charger_temp_mc,
                        self.scene.screen_on,
                    );
                }
            }
            self.last_scene_check_ms = now_ms;
        }

        // 3. Boost expiration check + due algorithm ticks
        self.boost.check_expired(now_ms, &mut self.cooling);
        self.evaluate_due_algorithms(now_ms, false);

        // 4. Check AIDL severity / cooling device transitions for framework callbacks
        let (_, changed_temps) = self.sensors.read_aidl_temperatures(None);
        let (_, changed_cdevs) = self.cooling.read_aidl_cooling_devices(None);
        (changed_temps, changed_cdevs)
    }

    fn evaluate_due_algorithms(&mut self, now_ms: u64, fast_forward: bool) {
        let nolimit = self.scene.cpu_nolimit_temp_mc;
        let usb_on = self.scene.usb_online;

        for mon in &mut self.monitor_states {
            if fast_forward || now_ms >= mon.next_due_ms {
                mon.tick(now_ms, &mut self.sensors, &mut self.cooling);
            }
        }
        for ss in &mut self.ss_states {
            if fast_forward || now_ms >= ss.next_due_ms {
                ss.tick(
                    now_ms,
                    fast_forward,
                    nolimit,
                    &mut self.sensors,
                    &mut self.cooling,
                );
            }
        }
        for pid in &mut self.pid_states {
            if fast_forward || now_ms >= pid.next_due_ms {
                pid.tick(now_ms, &mut self.sensors, &mut self.cooling);
            }
        }
        for sic in &mut self.sic_states {
            if fast_forward || now_ms >= sic.next_due_ms {
                sic.tick(now_ms, usb_on, &mut self.sensors, &mut self.cooling);
            }
        }
        for chrono in self.chrono_states.values_mut() {
            if fast_forward || now_ms >= chrono.next_due_ms {
                chrono.tick(now_ms, &mut self.sensors, &mut self.cooling);
            }
        }
    }

    /* ========================================================================
     * AIDL Query Helpers & Rich Diagnostic Dump (`dumpsys` / `--dump-status`)
     * ======================================================================== */

    pub fn query_temperatures(&mut self, filter: Option<TemperatureType>) -> Vec<Temperature> {
        self.sensors.read_aidl_temperatures(filter).0
    }

    pub fn query_thresholds(&self, filter: Option<TemperatureType>) -> Vec<TemperatureThreshold> {
        self.sensors.read_aidl_thresholds(filter)
    }

    pub fn query_cooling_devices(&mut self, filter: Option<CoolingType>) -> Vec<CoolingDevice> {
        self.cooling.read_aidl_cooling_devices(filter).0
    }

    pub fn forecast_skin(&mut self, seconds: i32) -> f32 {
        self.sensors.forecast_skin_temperature_c(seconds)
    }

    pub fn format_diagnostic_dump(&mut self) -> String {
        let skin_mc = self.sensors.read_sensor_mc("VIRTUAL-SENSOR0");
        let bat_soc = self.sensors.read_sensor_mc("BAT_SOC");
        let virt_poll = self.sensors.effective_sensor_polling_ms("VIRTUAL-SENSOR0");

        let mut out = String::with_capacity(4096);
        out.push_str("=== POCO F7 (onyx / SM8735) ColorOS 17 Thermal HAL & Engine ===\n");
        out.push_str(&format!(
            "Uptime: {:.1}s | Ticks: {} | Zones: {} | Cdevs: {}\n",
            self.now_ms() as f64 / 1000.0,
            self.tick_count,
            self.sensors.zone_count(),
            self.cooling.cdev_count()
        ));
        out.push_str(&format!(
            "ColorOS PowerMode: {} | Active sconfig: {} ({}) | Profile: {}\n",
            self.scene.power_mode.as_str(),
            self.scene.active_sconfig.0,
            self.scene.active_sconfig.label(),
            self.active_profile_name
        ));
        out.push_str(&format!(
            "Foreground App: '{}' | ScreenOn: {} | UsbOnline: {}\n",
            self.scene.foreground_pkg, self.scene.screen_on, self.scene.usb_online
        ));
        out.push_str(&format!(
            "VIRTUAL-SENSOR0 (skin): {:.3} °C (dynamic timer={} ms) | BAT_SOC: {}%\n",
            skin_mc as f32 / 1000.0,
            virt_poll,
            bat_soc
        ));
        out.push_str(&format!(
            "Active Rules: monitor={} ss={} pid={} sic={} chrono={}\n",
            self.monitor_states.len(),
            self.ss_states.len(),
            self.pid_states.len(),
            self.sic_states.len(),
            self.chrono_states.len()
        ));
        out.push_str("Cooling Targets:\n");
        for line in self.cooling.summary_lines() {
            out.push_str(&line);
            out.push('\n');
        }
        out
    }
}

/// Thread-safe handle driving `EngineCore` on a background `epoll` + `timerfd` +
/// `inotify` + `AF_NETLINK` worker thread.
pub struct ThermalEngineRuntime {
    pub core: Arc<Mutex<EngineCore>>,
    running: Arc<AtomicBool>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl ThermalEngineRuntime {
    pub fn start(callback: Option<HalEventCallback>) -> Arc<Self> {
        let core = Arc::new(Mutex::new(EngineCore::initialize()));
        let running = Arc::new(AtomicBool::new(true));

        let core_bg = Arc::clone(&core);
        let run_bg = Arc::clone(&running);

        let handle = thread::Builder::new()
            .name("thermal-loop".to_string())
            .spawn(move || run_event_loop(core_bg, run_bg, callback))
            .expect("spawn thermal-loop thread");

        Arc::new(Self {
            core,
            running,
            worker: Mutex::new(Some(handle)),
        })
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::SeqCst);
        if let Ok(mut w) = self.worker.lock() {
            if let Some(h) = w.take() {
                let _ = h.join();
            }
        }
        if let Ok(mut c) = self.core.lock() {
            c.cooling.restore_all_defaults();
        }
    }
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn run_event_loop(
    core: Arc<Mutex<EngineCore>>,
    running: Arc<AtomicBool>,
    callback: Option<HalEventCallback>,
) {
    use std::ffi::{c_void, CString};
    use std::mem::size_of;
    use thermal_ffi::linux::*;

    const TAG_TIMER: u64 = 1;
    const TAG_INOTIFY: u64 = 2;
    const TAG_NETLINK: u64 = 3;

    unsafe {
        let epfd = epoll_create1(EPOLL_CLOEXEC);
        let tfd = timerfd_create(CLOCK_MONOTONIC, TFD_NONBLOCK | TFD_CLOEXEC);
        if epfd < 0 || tfd < 0 {
            // Fallback to sleep loop if timerfd unavailable
            while running.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(1000));
                dispatch_step(&core, false, &callback);
            }
            return;
        }

        // Arm periodic 1000ms base timerfd tick
        let its = itimerspec {
            it_interval: timespec {
                tv_sec: 1,
                tv_nsec: 0,
            },
            it_value: timespec {
                tv_sec: 1,
                tv_nsec: 0,
            },
        };
        timerfd_settime(tfd, 0, &its, std::ptr::null_mut());

        let mut ev_t = epoll_event {
            events: EPOLLIN,
            data: epoll_data_t { u64_: TAG_TIMER },
        };
        epoll_ctl(epfd, EPOLL_CTL_ADD, tfd, &mut ev_t);

        // Watch /sys/class/thermal/thermal_message/{sconfig,boost,dynamic_tj} via inotify
        let ifd = inotify_init1(IN_NONBLOCK | IN_CLOEXEC);
        let mut wd_sconfig = -1;
        let mut wd_boost = -1;
        let mut wd_ttj = -1;
        if ifd >= 0 {
            let add_w = |p: &str| -> i32 {
                CString::new(p)
                    .ok()
                    .map(|cs| inotify_add_watch(ifd, cs.as_ptr(), IN_MODIFY | IN_CLOSE_WRITE))
                    .unwrap_or(-1)
            };
            wd_sconfig = add_w("/sys/class/thermal/thermal_message/sconfig");
            wd_boost = add_w("/sys/class/thermal/thermal_message/boost");
            wd_ttj = add_w("/sys/class/thermal/thermal_message/dynamic_tj");

            let mut ev_i = epoll_event {
                events: EPOLLIN,
                data: epoll_data_t { u64_: TAG_INOTIFY },
            };
            epoll_ctl(epfd, EPOLL_CTL_ADD, ifd, &mut ev_i);
        }

        // Optional kernel thermal uevent netlink fd
        let nl_fd = open_thermal_uevent_netlink_fd();
        if let Some(nfd) = nl_fd {
            let mut ev_n = epoll_event {
                events: EPOLLIN,
                data: epoll_data_t { u64_: TAG_NETLINK },
            };
            epoll_ctl(epfd, EPOLL_CTL_ADD, nfd, &mut ev_n);
        }

        let mut events = [epoll_event {
            events: 0,
            data: epoll_data_t { u64_: 0 },
        }; 8];

        while running.load(Ordering::Relaxed) {
            let nfds = epoll_wait(epfd, events.as_mut_ptr(), events.len() as i32, 1000);
            if nfds <= 0 {
                continue;
            }

            let mut do_step = false;
            let mut force_scene = false;

            for ev in &events[..nfds as usize] {
                match ev.data.u64_ {
                    TAG_TIMER => {
                        let mut expirations: u64 = 0;
                        let _ = read(
                            tfd,
                            &mut expirations as *mut u64 as *mut c_void,
                            size_of::<u64>(),
                        );
                        do_step = true;
                    }
                    TAG_INOTIFY => {
                        let mut ibuf = [0u8; 1024];
                        let n = read(ifd, ibuf.as_mut_ptr() as *mut c_void, ibuf.len());
                        if n > 0 {
                            let mut off = 0usize;
                            while off + size_of::<inotify_event>() <= n as usize {
                                let iev = &*(ibuf.as_ptr().add(off) as *const inotify_event);
                                if iev.wd == wd_sconfig {
                                    force_scene = true;
                                    do_step = true;
                                } else if iev.wd == wd_boost {
                                    if let Ok(mut c) = core.lock() {
                                        c.handle_boost_event();
                                    }
                                } else if iev.wd == wd_ttj {
                                    if let Ok(mut c) = core.lock() {
                                        c.handle_dynamic_ttj_event();
                                    }
                                }
                                off += size_of::<inotify_event>() + (iev.len as usize);
                            }
                        }
                    }
                    TAG_NETLINK => {
                        if let Some(nfd) = nl_fd {
                            if drain_thermal_uevent(nfd) {
                                do_step = true;
                            }
                        }
                    }
                    _ => {}
                }
            }

            if do_step {
                dispatch_step(&core, force_scene, &callback);
            }
        }

        if let Some(nfd) = nl_fd {
            close(nfd);
        }
        if ifd >= 0 {
            close(ifd);
        }
        close(tfd);
        close(epfd);
    }
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn run_event_loop(
    core: Arc<Mutex<EngineCore>>,
    running: Arc<AtomicBool>,
    callback: Option<HalEventCallback>,
) {
    while running.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(1000));
        dispatch_step(&core, false, &callback);
    }
}

fn dispatch_step(
    core: &Arc<Mutex<EngineCore>>,
    force_scene: bool,
    callback: &Option<HalEventCallback>,
) {
    let (temps, cdevs) = match core.lock() {
        Ok(mut c) => c.step_cycle(force_scene),
        Err(_) => return,
    };
    if (!temps.is_empty() || !cdevs.is_empty()) && callback.is_some() {
        if let Some(ref cb) = callback {
            cb(&temps, &cdevs);
        }
    }
}
