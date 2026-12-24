//! Cooling-device layer, ported from mi_thermald `devices.c`:
//! `select_device_target` arbitration, per-CPU `cpu_limits` / `scaling_max_freq` writers,
//! `hotplug_cpuN`, generic devices from `thermald-devices.conf`, virtual-sensor polling
//! devices, the synthetic `boost_limit`, boost lift/restore, and Dynamic TTJ zone programming.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use thermal_ffi::{get_system_property, tlog_info};
use thermal_types::{CoolingDevice, CoolingDeviceSpec, CoolingType};

use crate::sensors::{read_int_file, SensorManager};

const CPU_LIMITS: &str = "/sys/class/thermal/thermal_message/cpu_limits";
/// `sm8735_gpu_zones` / `sm8735_cpu_zones` (mi_thermald `.data` tables at 0x0bc6f8 / 0x0bc788).
const SM8735_TTJ_GPU_ZONES: &[&str] = &["gpu-0", "gpu-1", "gpu-2", "gpu-3", "gpu-4", "gpu-5"];
const SM8735_TTJ_CPU_ZONES: &[&str] = &[
    "cpu-2-0-0", "cpu-2-0-1", "cpu-1-0-0", "cpu-1-0-1", "cpu-1-2-0", "cpu-1-3-0", "cpu-1-4-0",
    "cpu-1-4-1", "cpu-0-0-0",
];
/// Devices whose level encodes `screen_on * 100 + screen_off` when >= 100 (`generic_set_level`).
const SCREEN_ENCODED: &[&str] = &["battery", "mag_wireless_charge", "wireless_charge", "wls_limit"];

#[derive(Debug, Clone)]
enum Actuator {
    /// Write the level to a file (sysfs node or cooling_device `cur_state`, clamped to `max_state`).
    File { path: PathBuf, max_state: Option<i64> },
    /// `thermal_message/cpu_limits`: `"cpuN <kHz>"`.
    CpuLimits,
    /// `/sys/devices/system/cpu/cpuN/online`: target 0 = online.
    Hotplug(PathBuf),
    /// Pure in-memory device (virtual-sensor polling period, `boost_limit`).
    Memory,
}

#[derive(Debug, Clone)]
pub struct Device {
    pub name: String,
    actuator: Actuator,
    pub def_target: i64,
    pub select_higher: bool,
    pub cur_target: i64,
    pub backup_target: i64,
    /// `-1` when no boost is active.
    pub boost_target: i64,
    /// Descending discrete levels (CPU `scaling_available_frequencies`).
    pub levels: Vec<i64>,
    /// One target per registered rule (`thermal_instance`).
    instances: HashMap<String, i64>,
}

/// How a boost directive moves `cur_target` (mi_thermald `boost_monitor`).
#[derive(Debug, Clone, Copy)]
pub enum BoostMode {
    /// CPU frequency: raise the cap if `v` is higher.
    Lift,
    /// GPU level: lower the state if `v` is lower.
    Lower,
    /// Cluster / hotplug: force `v`.
    Force,
}

#[derive(Debug, Clone)]
struct KernelCdev {
    cdev_type: String,
    cur_state_path: PathBuf,
    max_state: i64,
    aidl_type: Option<CoolingType>,
}

#[derive(Debug, Clone)]
struct TtjZone {
    trip_path: PathBuf,
    default_temp_mc: i32,
}

pub struct DeviceManager {
    devs: BTreeMap<String, Device>,
    kernel_cdevs: BTreeMap<String, KernelCdev>,
    ttj_gpu: Vec<TtjZone>,
    ttj_cpu: Vec<TtjZone>,
    last_ttj_gpu_mc: i32,
    last_ttj_cpu_mc: i32,
    last_aidl_cdev_states: HashMap<String, i64>,
    screen_on: bool,
}

impl DeviceManager {
    pub fn discover(specs: &[CoolingDeviceSpec], sensors: &SensorManager) -> Self {
        let kernel_cdevs = scan_kernel_cdevs();
        let mut devs = BTreeMap::new();

        // generic_devices_init: thermald-devices.conf entries that open cleanly.
        for spec in specs {
            let actuator = if let Some(cn) = &spec.cooling_name {
                match kernel_cdevs.get(cn) {
                    Some(k) => Actuator::File { path: k.cur_state_path.clone(), max_state: Some(k.max_state) },
                    None => continue,
                }
            } else if let Some(p) = spec.sysfs_path.as_ref().filter(|p| Path::new(p).exists()) {
                Actuator::File { path: p.into(), max_state: None }
            } else {
                continue;
            };
            devs.insert(spec.name.clone(), Device::new(&spec.name, actuator, spec.def_target, spec.select_higher));
        }

        // devices_init: cpu0..cpuN (cpu_limits preferred), hotplug_cpuN.
        for cpu in 0..cpu_count() {
            let base = format!("/sys/devices/system/cpu/cpu{cpu}");
            let levels = read_levels(&format!("{base}/cpufreq"));
            let cur_max = read_int_file(Path::new(&format!("{base}/cpufreq/scaling_max_freq"))).unwrap_or(0) as i64;
            let top = levels.first().copied().unwrap_or(0);
            let def = if levels.is_empty() { i32::MAX as i64 } else { cur_max.max(top) };
            let actuator = if Path::new(CPU_LIMITS).exists() {
                Actuator::CpuLimits
            } else if Path::new(&format!("{base}/cpufreq/scaling_max_freq")).exists() {
                Actuator::File { path: format!("{base}/cpufreq/scaling_max_freq").into(), max_state: None }
            } else {
                continue;
            };
            let mut d = Device::new(&format!("cpu{cpu}"), actuator, def, false);
            d.levels = levels;
            devs.insert(d.name.clone(), d);

            let online = PathBuf::from(format!("{base}/online"));
            let hp = format!("hotplug_cpu{cpu}");
            if online.exists() && !devs.contains_key(&hp) {
                devs.insert(hp.clone(), Device::new(&hp, Actuator::Hotplug(online), 0, true));
            }
        }

        // Synthetic `boost_limit` (`select_higher = 1`, default 0).
        devs.insert("boost_limit".into(), Device::new("boost_limit", Actuator::Memory, 0, true));

        let (ttj_gpu, ttj_cpu) = discover_ttj_zones(sensors);
        Self {
            devs, kernel_cdevs, ttj_gpu, ttj_cpu,
            last_ttj_gpu_mc: 0, last_ttj_cpu_mc: 0,
            last_aidl_cdev_states: HashMap::new(),
            screen_on: true,
        }
    }

    pub fn device(&self, name: &str) -> Option<&Device> {
        self.devs.get(name)
    }

    /// `device_init_v2`: each virtual sensor owns a polling-period device (default 1000 ms,
    /// `select_higher`) that `monitor` rules such as `[MONITOR-SENSOR0]` vote on.
    pub fn ensure_polling_device(&mut self, sensor: &str) {
        self.devs
            .entry(sensor.to_string())
            .or_insert_with(|| Device::new(sensor, Actuator::Memory, 1000, true));
    }

    pub fn has_device(&self, name: &str) -> bool {
        self.devs.contains_key(name)
    }

    pub fn cdev_count(&self) -> usize {
        self.kernel_cdevs.len()
    }

    pub fn discrete_levels_for(&self, name: &str) -> &[i64] {
        self.devs.get(name).map_or(&[], |d| d.levels.as_slice())
    }

    pub fn default_target_for(&self, name: &str) -> i64 {
        self.devs.get(name).map_or(0, |d| d.def_target)
    }

    pub fn current_target_for(&self, name: &str) -> i64 {
        self.devs.get(name).map_or(0, |d| d.cur_target)
    }

    /// `boost_monitor` gate: boost is refused while `boost_limit` is 1 or >= 4.
    pub fn is_boost_limited(&self) -> bool {
        let l = self.current_target_for("boost_limit");
        l >= 1 && (l & !1) != 2
    }

    pub fn set_screen_on(&mut self, on: bool) {
        if self.screen_on != on {
            self.screen_on = on;
            for n in SCREEN_ENCODED {
                if self.devs.contains_key(*n) {
                    self.write_level(n);
                }
            }
        }
    }

    /// `select_device_target`: register/replace `voter`'s target (`None` withdraws it) and re-arbitrate.
    pub fn vote(&mut self, name: &str, voter: &str, target: Option<i64>) {
        let Some(d) = self.devs.get_mut(name) else { return };
        match target {
            Some(t) => d.instances.insert(voter.to_string(), t),
            None => d.instances.remove(voter),
        };
        let mut best = d.def_target;
        for &t in d.instances.values() {
            if (d.select_higher && t > best) || (!d.select_higher && t < best) {
                best = t;
            }
        }
        d.backup_target = best;
        if d.boost_target >= 0 {
            best = if d.select_higher { best.min(d.boost_target) } else { best.max(d.boost_target) };
        }
        if best != d.cur_target {
            d.cur_target = best;
            self.write_level(name);
        }
    }

    /// Writes the target again when the node holds 0 or more than it. The charger driver clears
    /// `wired_chg_curr` on unplug and PPS renegotiation, while `vote` only writes changes, so a cap that
    /// outlives the unplug (15 W / 33 W) was never sent again. A lower reading is the adapter's own limit.
    pub fn resend_if_lost(&self, name: &str) {
        let Some(Device { actuator: Actuator::File { path, .. }, cur_target, .. }) = self.devs.get(name) else { return };
        if read_int_file(path).is_some_and(|v| v == 0 || i64::from(v) > *cur_target) {
            self.write_level(name);
        }
    }

    /// Boost directive (`boost_monitor`): lifts/forces the device above its thermal target.
    pub fn boost_set(&mut self, name: &str, value: i64, mode: BoostMode) {
        let Some(d) = self.devs.get_mut(name) else { return };
        d.boost_target = value;
        match mode {
            BoostMode::Lift if value > d.cur_target => d.cur_target = value,
            BoostMode::Lower if value < d.cur_target => d.cur_target = value,
            BoostMode::Force => d.cur_target = value,
            _ => {}
        }
        self.write_level(name);
    }

    /// `restore_expires`: drop the boost and return to the unboosted thermal target.
    pub fn boost_restore(&mut self, name: &str) {
        let Some(d) = self.devs.get_mut(name) else { return };
        if d.boost_target >= 0 {
            d.cur_target = d.backup_target;
            d.boost_target = -1;
            self.write_level(name);
        }
    }

    pub fn boost_active_devices(&self) -> Vec<String> {
        self.devs.values().filter(|d| d.boost_target >= 0).map(|d| d.name.clone()).collect()
    }

    /// Profile switch (`device_instance_remove_all_list`): drop every rule's target except `keep`'s, then
    /// re-arbitrate so devices the new profile does not control return to their defaults.
    pub fn clear_all_votes(&mut self, keep: Option<&str>) {
        let names: Vec<String> = self.devs.keys().cloned().collect();
        for n in names {
            if let Some(d) = self.devs.get_mut(&n) {
                d.instances.retain(|voter, _| Some(voter.as_str()) == keep);
            }
            self.vote(&n, "", None);
        }
    }

    /// Startup: force every writable device to its default so limits left by a previous daemon
    /// (stock `mi_thermald`, `thermal-engine-v2`) do not persist.
    pub fn restore_all_defaults(&mut self) {
        let names: Vec<String> = self.devs.keys().cloned().collect();
        for n in names {
            if let Some(d) = self.devs.get_mut(&n) {
                d.instances.clear();
                d.boost_target = -1;
                d.cur_target = d.def_target;
                d.backup_target = d.def_target;
            }
            self.write_level(&n);
        }
        self.apply_dynamic_ttj(0);
        tlog_info!("cooling devices reset to defaults ({} devices)", self.devs.len());
    }

    fn write_level(&self, name: &str) {
        let Some(d) = self.devs.get(name) else { return };
        let mut level = d.cur_target;
        if SCREEN_ENCODED.contains(&name) && level >= 100 {
            level = if self.screen_on { level / 100 } else { level % 100 };
        }
        match &d.actuator {
            Actuator::File { path, max_state } => {
                if let Some(m) = max_state {
                    level = level.clamp(0, *m);
                }
                let _ = fs::write(path, level.to_string());
                if name == "dynamic_ttj" {
                    // The node's inotify event is the primary trigger; apply directly as well.
                    self.apply_dynamic_ttj_deferred(level as i32);
                }
            }
            Actuator::CpuLimits => {
                let _ = fs::write(CPU_LIMITS, format!("{name} {level}"));
            }
            Actuator::Hotplug(p) => {
                let _ = fs::write(p, if level == 0 { "1" } else { "0" });
            }
            Actuator::Memory => {}
        }
    }

    fn apply_dynamic_ttj_deferred(&self, _raw: i32) {}

    /// `dynamic_ttj_monitor_thread`: `raw = gpu_degC * 1000 + cpu_degC`; 0 restores each zone's default trip.
    pub fn apply_dynamic_ttj(&mut self, raw_val: i32) {
        let (gpu_deg, cpu_deg) = ((raw_val / 1000) % 1000, raw_val % 1000);
        let (gpu_mc, cpu_mc) = (gpu_deg * 1000, cpu_deg * 1000);
        if gpu_mc != self.last_ttj_gpu_mc {
            for z in &self.ttj_gpu {
                let t = if gpu_deg != 0 { gpu_mc } else { z.default_temp_mc };
                let _ = fs::write(&z.trip_path, t.to_string());
            }
            self.last_ttj_gpu_mc = gpu_mc;
        }
        if cpu_mc != self.last_ttj_cpu_mc {
            for z in &self.ttj_cpu {
                let t = if cpu_deg != 0 { cpu_mc } else { z.default_temp_mc };
                let _ = fs::write(&z.trip_path, t.to_string());
            }
            self.last_ttj_cpu_mc = cpu_mc;
        }
    }

    /// AIDL cooling devices: kernel cdevs whose type is in the stock QTI HAL type map.
    pub fn read_aidl_cooling_devices(
        &mut self,
        filter_type: Option<CoolingType>,
    ) -> (Vec<CoolingDevice>, Vec<CoolingDevice>) {
        let (mut out, mut changed) = (Vec::new(), Vec::new());
        for (name, kc) in &self.kernel_cdevs {
            let Some(ctype) = kc.aidl_type else { continue };
            let val = fs::read_to_string(&kc.cur_state_path)
                .ok()
                .and_then(|s| s.trim().parse::<i64>().ok())
                .unwrap_or(0);
            let prev = self.last_aidl_cdev_states.insert(name.clone(), val);
            let cd = CoolingDevice {
                cooling_type: ctype, name: kc.cdev_type.clone(), value: val,
                power_limit_mw: 0, power_mw: 0, time_window_ms: 0,
            };
            if prev.is_some_and(|p| p != val) {
                changed.push(cd.clone());
            }
            if filter_type.map_or(true, |ft| ft == ctype) {
                out.push(cd);
            }
        }
        (out, changed)
    }

    /// Concise device summary for `dumpsys`.
    pub fn summary_lines(&self) -> Vec<String> {
        self.devs
            .values()
            .filter(|d| d.cur_target != d.def_target || d.boost_target >= 0 || !d.instances.is_empty())
            .map(|d| {
                format!(
                    "  {:<24} target={:<10} (def={:<10} rules={} boost={})",
                    d.name, d.cur_target, d.def_target, d.instances.len(), d.boost_target
                )
            })
            .collect()
    }
}

impl Device {
    fn new(name: &str, actuator: Actuator, def: i64, select_higher: bool) -> Self {
        Self {
            name: name.into(), actuator, def_target: def, select_higher,
            cur_target: def, backup_target: def, boost_target: -1,
            levels: Vec::new(), instances: HashMap::new(),
        }
    }
}

fn scan_kernel_cdevs() -> BTreeMap<String, KernelCdev> {
    let mut m = BTreeMap::new();
    let Ok(rd) = fs::read_dir("/sys/class/thermal") else { return m };
    for ent in rd.flatten() {
        if !ent.file_name().to_string_lossy().starts_with("cooling_device") {
            continue;
        }
        let base = ent.path();
        let Ok(t) = fs::read_to_string(base.join("type")) else { continue };
        let cdev_type = t.trim().to_string();
        let max_state = fs::read_to_string(base.join("max_state")).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        m.insert(cdev_type.clone(), KernelCdev {
            aidl_type: aidl_cooling_type(&cdev_type),
            cdev_type, cur_state_path: base.join("cur_state"), max_state,
        });
    }
    m
}

/// Stock `android.hardware.thermal-service.qti` `g_cdev_type_map`.
fn aidl_cooling_type(t: &str) -> Option<CoolingType> {
    use CoolingType::*;
    Some(match t {
        "battery" => Battery,
        "cdsp" | "cdsp_hw" => Npu,
        "gpu" | "thermal-devfreq-0" | "devfreq-3d00000.qcom,kgsl-3d0" => Gpu,
        "display-fps" => Display,
        "fan-max31760" => Fan,
        "modem_lte_dsc" | "modem_nr_dsc" | "modem_nr_scg_dsc" | "modem_tj" => Modem,
        "thermal-cluster-3-7" | "thermal-cluster-4-7" => Cpu,
        "thermal-pause-1" | "thermal-pause-10" | "thermal-pause-2" | "thermal-pause-20"
        | "thermal-pause-4" | "thermal-pause-40" | "thermal-pause-8" | "thermal-pause-80" => Cpu,
        _ => {
            let digit = |p: &str| t.strip_prefix(p).is_some_and(|r| r.len() == 1 && r.as_bytes()[0].is_ascii_digit());
            if digit("cpu-isolate") || digit("cpufreq-cpu") || digit("thermal-cpufreq-") {
                Cpu
            } else {
                return None;
            }
        }
    })
}

/// `devices_init`: highest present CPU index + 1.
fn cpu_count() -> usize {
    fs::read_to_string("/sys/devices/system/cpu/present")
        .ok()
        .and_then(|s| s.trim().rsplit('-').next().and_then(|n| n.parse::<usize>().ok()))
        .map_or(0, |n| n + 1)
}

/// `get_avai_freqs`: `scaling_available_frequencies` + `scaling_boost_frequencies`, descending.
fn read_levels(dir: &str) -> Vec<i64> {
    let mut v: Vec<i64> = ["scaling_available_frequencies", "scaling_boost_frequencies"]
        .iter()
        .filter_map(|f| fs::read_to_string(format!("{dir}/{f}")).ok())
        .flat_map(|s| s.split_whitespace().filter_map(|t| t.parse().ok()).collect::<Vec<i64>>())
        .collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v
}

/// `init_dynamic_zone_by_soc`: only the SM8735 tables are known for this target.
fn discover_ttj_zones(sensors: &SensorManager) -> (Vec<TtjZone>, Vec<TtjZone>) {
    let soc = get_system_property("ro.soc.model").unwrap_or_default();
    if soc != "SM8735" && soc != "SM8735P" {
        return (Vec::new(), Vec::new());
    }
    let zones = |names: &[&str]| {
        names
            .iter()
            .filter_map(|z| {
                let tp = PathBuf::from(format!("/sys/class/thermal/thermal_zone{}/trip_point_2_temp", sensors.zone_id(z)?));
                Some(TtjZone { default_temp_mc: read_int_file(&tp)?, trip_path: tp })
            })
            .collect()
    };
    (zones(SM8735_TTJ_GPU_ZONES), zones(SM8735_TTJ_CPU_ZONES))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu_dev(def: i64) -> Device {
        Device::new("cpu7", Actuator::Memory, def, false)
    }

    fn arbitrate(mgr: &mut DeviceManager, votes: &[(&str, i64)]) -> i64 {
        for (v, t) in votes {
            mgr.vote("d", v, Some(*t));
        }
        mgr.current_target_for("d")
    }

    fn mgr_with(d: Device) -> DeviceManager {
        let mut devs = BTreeMap::new();
        devs.insert("d".to_string(), Device { name: "d".into(), ..d });
        DeviceManager {
            devs, kernel_cdevs: BTreeMap::new(), ttj_gpu: vec![], ttj_cpu: vec![],
            last_ttj_gpu_mc: 0, last_ttj_cpu_mc: 0, last_aidl_cdev_states: HashMap::new(), screen_on: true,
        }
    }

    #[test]
    fn min_semantics_for_frequency_caps_and_boost_lift() {
        let mut m = mgr_with(cpu_dev(3_206_400));
        assert_eq!(arbitrate(&mut m, &[("ss", 2_841_600), ("bcl", 1_094_400)]), 1_094_400);
        m.boost_set("d", 2_956_800, BoostMode::Lift);
        assert_eq!(m.current_target_for("d"), 2_956_800);
        m.boost_restore("d");
        assert_eq!(m.current_target_for("d"), 1_094_400);
    }

    #[test]
    fn max_semantics_for_state_devices_and_boost_gate() {
        let mut m = mgr_with(Device::new("d", Actuator::Memory, 0, true));
        assert_eq!(arbitrate(&mut m, &[("a", 2), ("b", 6)]), 6);
        m.vote("d", "b", None);
        assert_eq!(m.current_target_for("d"), 2);
        let mut m = mgr_with(Device::new("boost_limit", Actuator::Memory, 0, true));
        m.devs.insert("boost_limit".into(), Device::new("boost_limit", Actuator::Memory, 0, true));
        m.vote("boost_limit", "x", Some(1));
        assert!(m.is_boost_limited());
        m.vote("boost_limit", "x", Some(2));
        assert!(!m.is_boost_limited());
    }

    #[test]
    fn a_cap_the_driver_cleared_is_sent_again() {
        let path = std::env::temp_dir().join(format!("fcc-{}", std::process::id()));
        let mut m = mgr_with(Device::new("d", Actuator::File { path: path.clone(), max_state: None }, 22_000_000, false));
        let node = |v: &str| fs::write(&path, v).unwrap();
        let read = || fs::read_to_string(&path).unwrap();
        m.vote("d", "user", Some(3_800_000));
        assert_eq!(read(), "3800000");
        for (held, after) in [("0", "3800000"), ("15600000", "3800000"), ("3800000\n", "3800000\n"), ("2000000", "2000000")] {
            node(held);
            m.resend_if_lost("d");
            assert_eq!(read(), after, "node held {held}");
        }
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn idle_vote_only_tightens_and_survives_a_profile_switch() {
        let mut m = mgr_with(cpu_dev(2_956_800));
        m.vote("d", "ss", Some(1_478_400));
        m.vote("d", "idle", Some(2_400_000)); // looser than the profile: no effect
        assert_eq!(m.current_target_for("d"), 1_478_400);
        m.vote("d", "idle", Some(633_600));
        assert_eq!(m.current_target_for("d"), 633_600);
        m.vote("d", "idle", None);
        assert_eq!(m.current_target_for("d"), 1_478_400);
        m.vote("d", "idle", Some(633_600));
        m.clear_all_votes(Some("idle")); // a profile switch keeps the idle vote: no unpause/repause flap
        assert_eq!(m.current_target_for("d"), 633_600);
        m.clear_all_votes(None);
        assert_eq!(m.current_target_for("d"), 2_956_800);
    }

    #[test]
    fn aidl_type_map_matches_stock() {
        assert_eq!(aidl_cooling_type("cpufreq-cpu7"), Some(CoolingType::Cpu));
        assert_eq!(aidl_cooling_type("cpufreq-cpu10"), None);
        assert_eq!(aidl_cooling_type("kgsl"), None);
        assert_eq!(aidl_cooling_type("thermal-pause-3C"), None);
    }
}
