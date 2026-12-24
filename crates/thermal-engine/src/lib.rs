//! `thermal-engine`: the mi_thermald control loop. One `epoll` loop multiplexes a one-shot
//! `timerfd` (re-armed to the earliest rule/sensor deadline), `inotify` on
//! `thermal_message/{sconfig,boost,dynamic_tj,special_cpu_limit}` and the kernel thermal uevent
//! socket; rules are evaluated by the `algo_*` modules and arbitrated by `DeviceManager`.

pub mod algo_monitor;
pub mod algo_sic;
pub mod charge;
pub mod algo_ss;
pub mod boost;
pub mod client_server;
pub mod heat;
pub mod idle;
pub mod scene;

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use thermal_config::ConfigRepository;
use thermal_ffi::{boottime_ms, tlog_info, tlog_warn};
use thermal_sysfs::{DeviceManager, SensorManager};
use thermal_types::{
    CoolingDevice, CoolingType, SconfigId, Temperature, TemperatureThreshold, TemperatureType,
    ThermalProfile,
};

use crate::algo_monitor::MonitorState;
use crate::algo_sic::SicState;
use crate::algo_ss::SsState;
use crate::boost::BoostController;
use crate::idle::IdleState;
use crate::scene::ColorOsSceneManager;

pub type HalEventCallback = Box<dyn Fn(&[Temperature], &[CoolingDevice]) + Send + Sync + 'static>;

const SCENE_CHECK_MS: u64 = 2000;
const MIN_WAKE_MS: u64 = 50;
const MAX_WAKE_MS: u64 = 2000;
const DEFAULT_SENSOR_POLL_MS: u64 = 1000;

/// Shared state behind one mutex so Binder threads (`getTemperatures`, `getCoolingDevices`,
/// `dumpsys`) and the control loop see one consistent view.
pub struct EngineCore {
    pub repo: ConfigRepository,
    pub sensors: SensorManager,
    pub devices: DeviceManager,
    pub scene: ColorOsSceneManager,
    pub active_profile_name: String,

    monitors: Vec<MonitorState>,
    ss_rules: Vec<SsState>,
    sic_rules: Vec<SicState>,
    virtual_sensors: Vec<String>,
    boost: BoostController,
    /// State of the ColorOS thermal-client sockets (`client_server`).
    pub clients: Arc<client_server::ClientServer>,

    /// Screen-off idle mode (`idle.rs`), the devices it voted on, and the skin temp it compares with `hot`.
    idle: IdleState,
    idle_voted: Vec<String>,
    skin_mc: i32,
    /// The next virtual refresh re-samples a held glitch: it is not subject to the idle floor.
    glitch_retry: bool,
    /// The built-in 45-59 degC ladder owns the CPU/GPU caps (profile CPU/GPU rules dropped at load).
    full_clocks: bool,
    heat: heat::Heat,
    heat_step: Option<usize>,
    /// The app's charging controls: whether the stop-at-% limit holds charging, and the last "user" vote.
    charge_stopped: bool,
    charge_vote: Option<i64>,
    /// Top speed was on at the last profile load (the scene check reloads when it changes).
    sic_top_speed: bool,
    /// The charge-current rule actually came from the No limits profile (`charge::swap_fcc_rules`).
    sic_top_speed_used: bool,
    /// Spacing of the last two virtual refreshes, for the skin forecast.
    refresh_gap_ms: u64,
    last_refresh_ms: u64,

    start_instant: Instant,
    next_virtual_refresh_ms: u64,
    last_scene_check_ms: u64,
    tick_count: u64,
}

impl EngineCore {
    pub fn initialize() -> Self {
        let repo = ConfigRepository::load_from_device();
        let sensors = SensorManager::discover();
        let mut sensors = sensors;
        let mut devices = DeviceManager::discover(&repo.cooling_specs, &sensors);
        let mut virtual_sensors = Vec::new();
        match repo.load_global_profile() {
            Some(g) => Self::register_sensors(&mut sensors, &mut devices, &mut virtual_sensors, &g),
            None => tlog_info!("no global-mode profile: virtual sensors unavailable"),
        }
        // Clear throttling left behind by a previous daemon before taking over.
        devices.restore_all_defaults();

        let mut scene = ColorOsSceneManager::new();
        let (init_sc, _) = scene.refresh(true).unwrap_or((SconfigId::NORMAL, scene.power_mode));
        devices.set_screen_on(scene.screen_on);

        let mut core = Self {
            repo,
            sensors,
            devices,
            scene,
            active_profile_name: String::new(),
            monitors: Vec::new(),
            ss_rules: Vec::new(),
            sic_rules: Vec::new(),
            virtual_sensors,
            boost: BoostController::default(),
            clients: Arc::default(),
            idle: IdleState::Active,
            idle_voted: Vec::new(),
            skin_mc: 0,
            glitch_retry: false,
            full_clocks: false,
            heat: heat::Heat::default(),
            heat_step: None,
            charge_stopped: false,
            charge_vote: None,
            sic_top_speed: false,
            sic_top_speed_used: false,
            refresh_gap_ms: DEFAULT_SENSOR_POLL_MS,
            last_refresh_ms: 0,
            start_instant: Instant::now(),
            next_virtual_refresh_ms: 0,
            last_scene_check_ms: 0,
            tick_count: 0,
        };
        core.apply_sconfig_switch(init_sc, 0);
        core
    }

    #[inline]
    pub fn now_ms(&self) -> u64 {
        self.start_instant.elapsed().as_millis() as u64
    }

    /// `thermal_config_switch`: load the profile mapped to `sc`, keep only rules whose sensor and
    /// devices exist (`filter_invalid_tci`), drop every vote of the old profile and evaluate the
    /// new one immediately with `ss` fast-forward (`config_switching`).
    pub fn apply_sconfig_switch(&mut self, sc: SconfigId, now_ms: u64) {
        let Some(prof) = self.repo.load_profile_for_sconfig(sc.0) else {
            tlog_info!("sconfig {} ({}): no usable profile, keeping the current one", sc.0, sc.label());
            return;
        };
        Self::register_sensors(&mut self.sensors, &mut self.devices, &mut self.virtual_sensors, &prof);
        self.devices.clear_all_votes(Some("idle")); // idle votes outlive the switch: no unpause/repause flap
        self.apply_charge_vote(true); // the clear dropped it

        let ThermalProfile { source_name, mut monitor_rules, ss_rules, mut sic_rules, .. } = prof;
        let top_speed = self.scene.charge_policy().top_speed;
        self.sic_top_speed = top_speed; // what was asked for, so the scene check doesn't reload every pass
        self.sic_top_speed_used = false;
        if top_speed {
            match self.repo.load_profile_for_sconfig(charge::TOP_SPEED_SCONFIG) {
                Some(p) => {
                    let sensors = &self.sensors;
                    self.sic_top_speed_used = charge::swap_fcc_rules(&mut sic_rules, p.sic_rules, |s| sensors.has_sensor(s));
                    tlog_info!("top speed: {} charge table", if self.sic_top_speed_used { p.source_name.as_str() } else { "keeping this profile's" });
                }
                None => tlog_warn!("top speed: no sconfig {} profile, keeping this one's charge table", charge::TOP_SPEED_SCONFIG),
            }
        }
        let (sensors, devices) = (&self.sensors, &self.devices);
        let full_clocks = self.scene.full_clocks();
        let usable = |sensor: &str, devs: &[String]| {
            sensors.has_sensor(sensor)
                && devs.iter().all(|d| devices.has_device(d))
                && !(full_clocks && devs.iter().any(|d| heat::owns(d)))
        };
        let (m0, s0, c0) = (monitor_rules.len(), ss_rules.len(), sic_rules.len());
        charge::drop_level_rule(&mut monitor_rules, &sic_rules, |r| usable(&r.sensor, &r.devices));
        self.monitors = monitor_rules
            .into_iter()
            .filter(|r| usable(&r.sensor, &r.devices))
            .map(|r| MonitorState::new(r, now_ms))
            .collect();
        self.ss_rules = ss_rules
            .into_iter()
            .filter(|r| usable(&r.sensor, &r.devices))
            .map(|r| SsState::new(r, now_ms))
            .collect();
        let (chg, scr) = (self.scene.charger_temp_mc, self.scene.screen_on);
        self.sic_rules = sic_rules
            .into_iter()
            .filter(|r| usable(&r.sensor, &r.devices))
            .map(|r| SicState::new(r, chg, scr, now_ms))
            .collect();

        tlog_info!(
            "profile {} for sconfig {} ({}): monitor {}/{} ss {}/{} sic {}/{} (active/parsed)",
            source_name, sc.0, sc.label(),
            self.monitors.len(), m0, self.ss_rules.len(), s0, self.sic_rules.len(), c0
        );
        self.active_profile_name = source_name;
        // clear_all_votes dropped the ladder's votes: start it over for the new profile.
        self.full_clocks = full_clocks;
        self.heat = heat::Heat::default();
        self.heat_step = None;
        self.apply_heat_votes();
        self.next_virtual_refresh_ms = now_ms;
        self.evaluate_due(now_ms, true);
    }

    /// Registers a profile's simulated/virtual sensors (and each virtual sensor's polling device).
    fn register_sensors(
        sensors: &mut SensorManager,
        devices: &mut DeviceManager,
        names: &mut Vec<String>,
        prof: &ThermalProfile,
    ) {
        sensors.configure_profile_sensors(&prof.simulated_sensors, &prof.virtual_sensors);
        for v in &prof.virtual_sensors {
            devices.ensure_polling_device(&v.name);
            if !names.contains(&v.name) {
                names.push(v.name.clone());
            }
        }
    }

    pub fn handle_boost_event(&mut self) {
        let now_ms = self.now_ms();
        if let Ok(msg) = fs::read_to_string("/sys/class/thermal/thermal_message/boost") {
            self.boost.handle_message(&msg, now_ms, &mut self.devices);
        }
    }

    pub fn handle_dynamic_ttj_event(&mut self) {
        if let Ok(s) = fs::read_to_string("/sys/class/thermal/thermal_message/dynamic_tj") {
            if let Ok(v) = s.trim().parse::<i32>() {
                self.devices.apply_dynamic_ttj(v);
            }
        }
    }

    /// `update_special_cpu_limit`: feeds the written value to every `*SPECIAL-CPU-LIMIT*` monitor rule.
    pub fn handle_special_cpu_limit_event(&mut self) {
        let Ok(s) = fs::read_to_string("/sys/class/thermal/thermal_message/special_cpu_limit") else { return };
        let Ok(v) = s.trim().parse::<i32>() else { return };
        for m in self.monitors.iter_mut().filter(|m| m.rule.name.contains("SPECIAL-CPU-LIMIT")) {
            m.evaluate(v, &mut self.devices);
        }
    }

    /// One scheduler pass: virtual-sensor refresh, scene check, boost expiry, due rules.
    /// Returns the AIDL temperatures / cooling devices that changed since the last pass.
    pub fn step_cycle(&mut self, force_scene_check: bool) -> (Vec<Temperature>, Vec<CoolingDevice>) {
        let now_ms = self.now_ms();
        self.tick_count += 1;

        // Sensors are read at the profile's polling period; the AIDL change sweep rides on the same pass.
        let refreshed = now_ms >= self.next_virtual_refresh_ms;
        if refreshed {
            let glitch = self.sensors.refresh_virtual_and_simulated();
            self.skin_mc = self.sensors.read_sensor_mc("VIRTUAL-SENSOR0");
            self.glitch_retry = glitch;
            if !glitch {
                self.refresh_gap_ms = now_ms.saturating_sub(self.last_refresh_ms).max(MIN_WAKE_MS);
                self.last_refresh_ms = now_ms;
            }
            self.next_virtual_refresh_ms = now_ms + if glitch { 1000 } else { self.sensor_poll_ms() };
            self.apply_heat_votes();
        }

        if force_scene_check || now_ms.saturating_sub(self.last_scene_check_ms) >= SCENE_CHECK_MS {
            let (prev_chg, prev_screen) = (self.scene.charger_temp_mc, self.scene.screen_on);
            let switched = self.scene.refresh(false);
            self.update_idle();
            if let Some((sc, _)) = switched {
                self.devices.set_screen_on(self.scene.screen_on);
                self.apply_sconfig_switch(sc, now_ms);
            } else if self.scene.full_clocks() != self.full_clocks
                || self.scene.charge_policy().top_speed != self.sic_top_speed
            {
                // Screen or power mode changed without a new sconfig: reload it to add or drop its CPU/GPU rules.
                // Top speed toggled: reload it to swap the charge (SIC) table.
                self.devices.set_screen_on(self.scene.screen_on);
                self.apply_sconfig_switch(self.scene.active_sconfig, now_ms);
            } else if self.scene.charger_temp_mc != prev_chg || self.scene.screen_on != prev_screen {
                self.devices.set_screen_on(self.scene.screen_on);
                for sic in &mut self.sic_rules {
                    sic.recompute_headroom_bounds(self.scene.charger_temp_mc, self.scene.screen_on);
                }
            }
            self.apply_charge_vote(false);
            if self.scene.usb_online {
                self.devices.resend_if_lost(charge::DEVICE);
            }
            self.last_scene_check_ms = now_ms;
        }
        self.update_idle(); // Pending -> Idle needs no scene change

        self.boost.check_expired(now_ms, &mut self.devices);
        self.evaluate_due(now_ms, false);

        if !refreshed {
            return (Vec::new(), Vec::new());
        }
        let (_, changed_temps) = self.sensors.read_aidl_temperatures(None);
        let (_, changed_cdevs) = self.devices.read_aidl_cooling_devices(None);
        (changed_temps, changed_cdevs)
    }

    fn apply_charge_vote(&mut self, force: bool) {
        let policy = self.scene.charge_policy();
        // Only the stop-at-% limit needs the level; without one it is not read.
        let cap = policy.limit_pct.and_then(|_| {
            thermal_sysfs::read_int_file(std::path::Path::new("/sys/class/power_supply/battery/capacity"))
        });
        let was = self.charge_stopped;
        let v = charge::vote(policy, cap, self.scene.usb_online, &mut self.charge_stopped);
        if was != self.charge_stopped {
            tlog_info!("charge limit: charging {} at {:?}%", if self.charge_stopped { "held" } else { "resumed" }, cap);
        }
        if force || v != self.charge_vote {
            self.charge_vote = v;
            self.devices.vote(charge::DEVICE, charge::VOTER, v);
        }
    }

    fn update_idle(&mut self) {
        let next = self.idle.next(self.scene.screen_on, self.scene.usb_online, boottime_ms(), idle::ENTER_DELAY_MS);
        if (next == IdleState::Idle) != (self.idle == IdleState::Idle) {
            tlog_info!("idle mode {}", if next == IdleState::Idle { "on" } else { "off" });
            self.idle = next;
            self.apply_idle_votes();
        } else {
            self.idle = next;
        }
    }

    /// Votes `idle::VOTES` as voter `"idle"` while idle and withdraws every earlier idle vote otherwise.
    /// Votes the ladder step for the current skin temperature (full clocks only); re-votes only on a step change.
    fn apply_heat_votes(&mut self) {
        let step = if self.full_clocks { self.heat.step(self.skin_mc) } else { None };
        if step == self.heat_step {
            return;
        }
        tlog_info!("heat ladder step {:?} -> {:?} at skin {} mC", self.heat_step, step, self.skin_mc);
        self.heat_step = step;
        for &(dev, caps) in heat::LADDER {
            if !self.devices.has_device(dev) {
                continue;
            }
            let v = step.map(|i| idle::snap_down(caps[i], self.devices.discrete_levels_for(dev)));
            self.devices.vote(dev, "heat", v);
        }
    }

    fn apply_idle_votes(&mut self) {
        for dev in std::mem::take(&mut self.idle_voted) {
            self.devices.vote(&dev, "idle", None);
        }
        if self.idle != IdleState::Idle {
            return;
        }
        for &(dev, val) in idle::VOTES {
            if !self.devices.has_device(dev) {
                continue;
            }
            let v = idle::snap_down(val, self.devices.discrete_levels_for(dev));
            self.devices.vote(dev, "idle", Some(v));
            self.idle_voted.push(dev.to_string());
        }
    }

    /// Shortest polling period among the virtual sensors (each is a device, see
    /// `DeviceManager::ensure_polling_device`).
    fn sensor_poll_ms(&self) -> u64 {
        self.virtual_sensors
            .iter()
            .map(|v| self.devices.current_target_for(v).max(MIN_WAKE_MS as i64) as u64)
            .min()
            .unwrap_or(DEFAULT_SENSOR_POLL_MS)
    }

    /// Milliseconds until the earliest deadline, for re-arming the one-shot timerfd.
    pub fn next_wake_ms(&self) -> u64 {
        let now = self.now_ms();
        let due = self
            .monitors.iter().map(|m| m.next_due_ms)
            .chain(self.ss_rules.iter().map(|s| s.next_due_ms))
            .chain(self.sic_rules.iter().map(|s| s.next_due_ms))
            .chain([self.next_virtual_refresh_ms, self.last_scene_check_ms + SCENE_CHECK_MS])
            .min()
            .unwrap_or(now + MAX_WAKE_MS);
        // Idle: rules and the scene poll just run late; screen-on and charger arrive by inotify.
        let floor = idle::wait_floor_ms(self.idle, self.skin_mc, MIN_WAKE_MS);
        let slow = due.saturating_sub(now).clamp(floor, MAX_WAKE_MS.max(floor));
        // Boost expiry and a glitch re-sample keep their own time even while idle.
        let fast = self.boost.deadline_ms.into_iter()
            .chain(self.glitch_retry.then_some(self.next_virtual_refresh_ms))
            .min()
            .map_or(u64::MAX, |d| d.saturating_sub(now).max(MIN_WAKE_MS));
        slow.min(fast)
    }

    fn evaluate_due(&mut self, now_ms: u64, switching: bool) {
        let nolimit = self.scene.cpu_nolimit_temp_mc;
        let usb_on = self.scene.usb_online;
        for m in &mut self.monitors {
            if switching || now_ms >= m.next_due_ms {
                m.tick(now_ms, &mut self.sensors, &mut self.devices);
            }
        }
        for s in &mut self.ss_rules {
            if switching || now_ms >= s.next_due_ms {
                s.tick(now_ms, switching, nolimit, &mut self.sensors, &mut self.devices);
            }
        }
        for c in &mut self.sic_rules {
            if switching || now_ms >= c.next_due_ms {
                c.tick(now_ms, usb_on, &mut self.sensors, &mut self.devices);
            }
        }
    }

    /* ---- AIDL query helpers and `dumpsys` ---- */

    pub fn query_temperatures(&mut self, filter: Option<TemperatureType>) -> Vec<Temperature> {
        self.sensors.read_aidl_temperatures(filter).0
    }

    pub fn query_thresholds(&self, filter: Option<TemperatureType>) -> Vec<TemperatureThreshold> {
        self.sensors.read_aidl_thresholds(filter)
    }

    pub fn query_cooling_devices(&mut self, filter: Option<CoolingType>) -> Vec<CoolingDevice> {
        self.devices.read_aidl_cooling_devices(filter).0
    }

    pub fn forecast_skin(&mut self, seconds: i32) -> f32 {
        self.sensors.forecast_skin_temperature_c(seconds, self.refresh_gap_ms)
    }

    pub fn format_diagnostic_dump(&mut self) -> String {
        let skin_mc = self.sensors.read_sensor_mc("VIRTUAL-SENSOR0");
        let mut out = String::with_capacity(4096);
        out.push_str("=== thermal-service (mi_thermald engine, ColorOS 17) ===\n");
        out.push_str(&format!(
            "Uptime: {:.1}s | Ticks: {} | Zones: {} | Cdevs: {}\n",
            self.now_ms() as f64 / 1000.0,
            self.tick_count,
            self.sensors.zone_count(),
            self.devices.cdev_count()
        ));
        out.push_str(&format!(
            "PowerMode: {} | sconfig: {} ({}) | Profile: {}\n",
            self.scene.power_mode.as_str(),
            self.scene.active_sconfig.0,
            self.scene.active_sconfig.label(),
            self.active_profile_name
        ));
        out.push_str(&format!(
            "Foreground: '{}' | ScreenOn: {} | UsbOnline: {} | cpu_nolimit_temp: {} | Idle: {:?} votes {:?}\n",
            self.scene.foreground_pkg, self.scene.screen_on, self.scene.usb_online,
            self.scene.cpu_nolimit_temp_mc, self.idle, self.idle_voted
        ));
        out.push_str(&format!(
            "Charge: {:?} | held at limit: {} | vote {:?} | {} now {} | top speed table: {}\n",
            self.scene.charge_policy(), self.charge_stopped, self.charge_vote,
            charge::DEVICE, self.devices.current_target_for(charge::DEVICE), self.sic_top_speed_used
        ));
        out.push_str(&format!(
            "VIRTUAL-SENSOR0: {:.3} C (poll {} ms) | full clocks: {} heat step {:?}\n",
            skin_mc as f32 / 1000.0,
            self.devices.current_target_for("VIRTUAL-SENSOR0"),
            self.full_clocks, self.heat_step
        ));
        out.push_str(&format!(
            "Rules: monitor={} ss={} sic={}\nDevices off default:\n",
            self.monitors.len(), self.ss_rules.len(), self.sic_rules.len()
        ));
        out.push_str(&self.clients.status_line());
        out.push('\n');
        for line in self.devices.summary_lines() {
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
        #[cfg(unix)]
        if let Err(e) = client_server::start(core.lock().map(|c| Arc::clone(&c.clients)).unwrap_or_default()) {
            tlog_info!("thermal client sockets unavailable: {e}");
        }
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
            c.devices.restore_all_defaults();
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
    use thermal_sysfs::{drain_thermal_uevent, open_thermal_uevent_netlink_fd};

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

        // One-shot timer, re-armed after every pass to the earliest rule/sensor deadline.
        let arm = |ms: u64| {
            let its = itimerspec {
                it_interval: timespec { tv_sec: 0, tv_nsec: 0 },
                it_value: timespec { tv_sec: (ms / 1000) as i64, tv_nsec: ((ms % 1000) * 1_000_000) as i64 },
            };
            timerfd_settime(tfd, 0, &its, std::ptr::null_mut());
        };
        arm(MIN_WAKE_MS);
        let mut wait_ms = MAX_WAKE_MS;

        let mut ev_t = epoll_event {
            events: EPOLLIN,
            data: epoll_data_t { u64_: TAG_TIMER },
        };
        epoll_ctl(epfd, EPOLL_CTL_ADD, tfd, &mut ev_t);

        // Watch /sys/class/thermal/thermal_message/{sconfig,boost,dynamic_tj,special_cpu_limit} via inotify
        let ifd = inotify_init1(IN_NONBLOCK | IN_CLOEXEC);
        let mut wd_sconfig = -1;
        let mut wd_boost = -1;
        let mut wd_ttj = -1;
        let mut wd_special = -1;
        // `device_screen_monitor` / `usb_monitor` / `charger_temp_thread` / `cpu_nolimit_temp_thread`:
        // each change re-runs the scene check at once (lets the idle poll be slow).
        let mut wd_state = [-1i32; 4];
        // PifManager's scene.json folder. Absent until the app first saves: retried on every pass.
        // Refused (no SELinux "watch"): given up after one try, the 2 s scene poll still applies it.
        let app_dir = CString::new(crate::scene::APP_SCENE_DIR).unwrap();
        let mut wd_app = -1;
        let mut app_watch_refused = false;
        let watch_app = || inotify_add_watch(ifd, app_dir.as_ptr(), IN_CLOSE_WRITE | IN_MOVED_TO);
        if ifd >= 0 {
            let add_w = |p: &str| -> i32 {
                CString::new(p)
                    .ok()
                    // IN_MODIFY only, like mi_thermald: the framework writes screen_state without a close,
                    // and adding IN_CLOSE_WRITE delivered every `echo` to the boost node twice.
                    .map(|cs| inotify_add_watch(ifd, cs.as_ptr(), IN_MODIFY))
                    .unwrap_or(-1)
            };
            wd_sconfig = add_w("/sys/class/thermal/thermal_message/sconfig");
            wd_boost = add_w("/sys/class/thermal/thermal_message/boost");
            wd_ttj = add_w("/sys/class/thermal/thermal_message/dynamic_tj");
            wd_special = add_w("/sys/class/thermal/thermal_message/special_cpu_limit");
            for (wd, node) in wd_state.iter_mut().zip(["screen_state", "usb_online", "charger_temp", "cpu_nolimit_temp"]) {
                *wd = add_w(&format!("/sys/class/thermal/thermal_message/{node}"));
            }

            wd_app = watch_app();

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
            // Backstop only: the timerfd is the real deadline.
            let nfds = epoll_wait(epfd, events.as_mut_ptr(), events.len() as i32, (wait_ms + 1000) as i32);
            if nfds <= 0 {
                continue;
            }

            let mut do_step = false;
            let mut force_scene = false;

            for ev in &events[..nfds as usize] {
                match ev.data.u64_ {
                    TAG_TIMER => {
                        if ifd >= 0 && wd_app < 0 && !app_watch_refused {
                            wd_app = watch_app();
                            app_watch_refused = wd_app < 0
                                && std::io::Error::last_os_error().raw_os_error() != Some(2); // ENOENT
                        }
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
                                if iev.wd == wd_sconfig || (iev.wd >= 0 && wd_state.contains(&iev.wd)) {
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
                                } else if iev.wd == wd_app {
                                    if iev.mask & IN_IGNORED != 0 {
                                        wd_app = -1; // folder deleted (app data cleared): re-watch later
                                    } else {
                                        force_scene = true;
                                        do_step = true;
                                    }
                                } else if iev.wd == wd_special {
                                    if let Ok(mut c) = core.lock() {
                                        c.handle_special_cpu_limit_event();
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
            if let Ok(c) = core.lock() {
                wait_ms = c.next_wake_ms();
                arm(wait_ms);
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
