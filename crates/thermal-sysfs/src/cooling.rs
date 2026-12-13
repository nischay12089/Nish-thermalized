//! POCO F7 (`onyx`, SM8735) Cooling Device Discovery, Multi-Rule Vote Arbitrator,
//! Dual Xiaomi/ColorOS Charger & CPU Policy Actuator, and Dynamic TTJ Controller.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use thermal_ffi::tlog_info;
use thermal_types::{CoolingDevice, CoolingDeviceSpec, CoolingType};

use crate::sensors::{read_int_file, SensorManager};

/// SM8735 GPU & CPU zones controlled by `Dynamic TTJ` (`trip_point_2_temp`).
const SM8735_TTJ_GPU_ZONES: &[&str] = &[
    "gpu-0", "gpu-1", "gpu-2", "gpu-3", "gpu-4", "gpu-5",
];
const SM8735_TTJ_CPU_ZONES: &[&str] = &[
    "cpu-2-0-0", "cpu-2-0-1", "cpu-1-0-0", "cpu-1-0-1",
    "cpu-1-2-0", "cpu-1-3-0", "cpu-1-4-0", "cpu-1-4-1", "cpu-0-0-0",
];

#[derive(Debug, Clone)]
struct KernelCdevNode {
    cdev_type: String,
    cur_state_path: PathBuf,
    max_state: i64,
    aidl_type: Option<CoolingType>,
}

#[derive(Debug, Clone)]
pub struct LogicalCoolingDevice {
    pub spec: CoolingDeviceSpec,
    /// Descending discrete levels (e.g. CPU `scaling_available_frequencies` in kHz)
    /// used by `Step-Wise (ss)` 1-step-per-tick frequency transitions.
    pub discrete_levels_desc: Vec<i64>,
    pub cur_target: i64,
    pub boost_override: Option<i64>,
    /// Active votes keyed by rule name (`"INDIA-SS-CPU7"`, `"chrono:..."`, etc.).
    pub votes: HashMap<String, i64>,
}

#[derive(Debug, Clone)]
struct DynamicTtjZone {
    trip_path: PathBuf,
    default_temp_mc: i32,
}

pub struct CoolingManager {
    kernel_cdevs: HashMap<String, KernelCdevNode>,
    logical_devs: HashMap<String, LogicalCoolingDevice>,
    ttj_gpu_zones: Vec<DynamicTtjZone>,
    ttj_cpu_zones: Vec<DynamicTtjZone>,
    last_ttj_gpu_mc: i32,
    last_ttj_cpu_mc: i32,
    last_aidl_cdev_states: HashMap<String, i64>,
}

impl CoolingManager {
    pub fn discover(specs: &[CoolingDeviceSpec], sensors: &SensorManager) -> Self {
        let mut kernel_cdevs = HashMap::new();
        if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
            for ent in entries.flatten() {
                let fname = ent.file_name().to_string_lossy().to_string();
                if fname.starts_with("cooling_device") {
                    let base = ent.path();
                    if let Ok(t) = fs::read_to_string(base.join("type")) {
                        let cdev_type = t.trim().to_string();
                        let max_state = fs::read_to_string(base.join("max_state"))
                            .ok()
                            .and_then(|s| s.trim().parse::<i64>().ok())
                            .unwrap_or(0);
                        let aidl_type = classify_aidl_cooling_type(&cdev_type);
                        kernel_cdevs.insert(
                            cdev_type.clone(),
                            KernelCdevNode {
                                cdev_type,
                                cur_state_path: base.join("cur_state"),
                                max_state,
                                aidl_type,
                            },
                        );
                    }
                }
            }
        }

        // Read available CPU cluster frequencies (sorted descending) for discrete SS stepping
        let policy_freqs = read_cpu_policy_frequencies();

        let mut logical_devs = HashMap::new();
        for spec in specs {
            let discrete_levels_desc = match spec.name.as_str() {
                "cpu0" => policy_freqs.get(&0).cloned().unwrap_or_default(),
                "cpu2" | "cpu3" | "cpu4" => policy_freqs.get(&2).cloned().unwrap_or_default(),
                "cpu5" | "cpu6" => policy_freqs.get(&5).cloned().unwrap_or_default(),
                "cpu7" => policy_freqs.get(&7).cloned().unwrap_or_default(),
                _ => Vec::new(),
            };
            let mut adj_spec = spec.clone();
            if let Some(&top_freq) = discrete_levels_desc.first() {
                if !adj_spec.select_higher && top_freq > adj_spec.def_target {
                    adj_spec.def_target = top_freq;
                }
            }
            logical_devs.insert(
                adj_spec.name.clone(),
                LogicalCoolingDevice {
                    cur_target: adj_spec.def_target,
                    spec: adj_spec,
                    discrete_levels_desc,
                    boost_override: None,
                    votes: HashMap::new(),
                },
            );
        }

        // Discover SM8735 Dynamic TTJ trip_point_2_temp nodes
        let mut ttj_gpu_zones = Vec::new();
        for z in SM8735_TTJ_GPU_ZONES {
            if let Some(id) = sensors.zone_id(z) {
                let tp = PathBuf::from(format!(
                    "/sys/class/thermal/thermal_zone{id}/trip_point_2_temp"
                ));
                if let Some(def_t) = read_int_file(&tp) {
                    ttj_gpu_zones.push(DynamicTtjZone {
                        trip_path: tp,
                        default_temp_mc: def_t,
                    });
                }
            }
        }

        let mut ttj_cpu_zones = Vec::new();
        for z in SM8735_TTJ_CPU_ZONES {
            if let Some(id) = sensors.zone_id(z) {
                let tp = PathBuf::from(format!(
                    "/sys/class/thermal/thermal_zone{id}/trip_point_2_temp"
                ));
                if let Some(def_t) = read_int_file(&tp) {
                    ttj_cpu_zones.push(DynamicTtjZone {
                        trip_path: tp,
                        default_temp_mc: def_t,
                    });
                }
            }
        }

        Self {
            kernel_cdevs,
            logical_devs,
            ttj_gpu_zones,
            ttj_cpu_zones,
            last_ttj_gpu_mc: 0,
            last_ttj_cpu_mc: 0,
            last_aidl_cdev_states: HashMap::new(),
        }
    }

    pub fn cdev_count(&self) -> usize {
        self.kernel_cdevs.len()
    }

    pub fn discrete_levels_for(&self, dev_name: &str) -> &[i64] {
        self.logical_devs
            .get(dev_name)
            .map(|d| d.discrete_levels_desc.as_slice())
            .unwrap_or(&[])
    }

    pub fn default_target_for(&self, dev_name: &str) -> i64 {
        self.logical_devs
            .get(dev_name)
            .map(|d| d.spec.def_target)
            .unwrap_or(0)
    }

    pub fn current_target_for(&self, dev_name: &str) -> i64 {
        self.logical_devs
            .get(dev_name)
            .map(|d| d.cur_target)
            .unwrap_or(0)
    }

    pub fn is_boost_limited(&self) -> bool {
        self.current_target_for("boost_limit") > 0
    }

    /// Casts or updates a rule's vote on `dev_name` (or clears the vote if `target == None`)
    /// and actuates the winning hardware target if it changed.
    pub fn vote(&mut self, dev_name: &str, voter: &str, target: Option<i64>) {
        let Some(dev) = self.logical_devs.get_mut(dev_name) else {
            return;
        };
        match target {
            Some(v) => {
                dev.votes.insert(voter.to_string(), v);
            }
            None => {
                dev.votes.remove(voter);
            }
        }
        self.recompute_and_apply(dev_name, false);
    }

    /// Sets or clears a temporary boost override (`thermal_message/boost` or `PerfBreak`).
    pub fn set_boost_override(&mut self, dev_name: &str, target: Option<i64>) {
        let Some(dev) = self.logical_devs.get_mut(dev_name) else {
            return;
        };
        dev.boost_override = target;
        self.recompute_and_apply(dev_name, false);
    }

    pub fn clear_all_boost_overrides(&mut self) {
        let names: Vec<String> = self.logical_devs.keys().cloned().collect();
        for n in names {
            if let Some(d) = self.logical_devs.get_mut(&n) {
                if d.boost_override.take().is_some() {
                    self.recompute_and_apply(&n, false);
                }
            }
        }
    }

    /// Clears non-persistent votes (preserving `chrono:*` votes across `sconfig` transitions,
    /// matching `chrono_thermal_instance_restore()` in `mi_thermald`).
    pub fn clear_non_persistent_votes(&mut self) {
        let names: Vec<String> = self.logical_devs.keys().cloned().collect();
        for n in names {
            if let Some(d) = self.logical_devs.get_mut(&n) {
                d.votes.retain(|k, _| k.starts_with("chrono:"));
            }
            self.recompute_and_apply(&n, false);
        }
    }

    /// Unconditionally resets all cooling devices, CPU policies, GPU states, charger
    /// currents, and Dynamic TTJ trips to unthrottled hardware defaults.
    pub fn restore_all_defaults(&mut self) {
        let names: Vec<String> = self.logical_devs.keys().cloned().collect();
        for n in names {
            if let Some(d) = self.logical_devs.get_mut(&n) {
                d.votes.clear();
                d.boost_override = None;
            }
            self.recompute_and_apply(&n, true);
        }
        self.apply_dynamic_ttj(0);
        // Ensure ColorOS oplus_chg cool_down is also released
        let _ = fs::write("/sys/class/oplus_chg/battery/cool_down", "0");
        let _ = fs::write("/sys/class/oplus_chg/battery/normal_cool_down", "0");
        tlog_info!("Restored all POCO F7 cooling devices and CPU/GPU/charger limits to defaults");
    }

    fn recompute_and_apply(&mut self, dev_name: &str, force_hw_write: bool) {
        let boost_blocked = self
            .logical_devs
            .get("boost_limit")
            .map(|b| compute_winning_vote(b) > 0)
            .unwrap_or(false);

        let Some(dev) = self.logical_devs.get_mut(dev_name) else {
            return;
        };

        let mut winning = compute_winning_vote(dev);
        if !boost_blocked {
            if let Some(b_val) = dev.boost_override {
                winning = b_val;
            }
        }

        if !force_hw_write && winning == dev.cur_target {
            return;
        }
        dev.cur_target = winning;

        let spec = dev.spec.clone();
        let levels = dev.discrete_levels_desc.clone();

        if spec.name == "dynamic_ttj" {
            if let Some(ref p) = spec.sysfs_path {
                let _ = fs::write(p, winning.to_string());
            }
            self.apply_dynamic_ttj(winning as i32);
            return;
        }

        // CPU cluster frequency policy actuation (policy0/2/5/7 + cpu_limits + cpufreq-cpu* cdev)
        if let Some(policy_cpu) = match spec.name.as_str() {
            "cpu0" => Some(0),
            "cpu2" | "cpu3" | "cpu4" => Some(2),
            "cpu5" | "cpu6" => Some(5),
            "cpu7" => Some(7),
            _ => None,
        } {
            let policy_max_Vote = if policy_cpu == 2 {
                // Aggregate across cpu2, cpu3, cpu4 aliases sharing policy2
                ["cpu2", "cpu3", "cpu4"]
                    .iter()
                    .filter_map(|n| self.logical_devs.get(*n).map(|d| d.cur_target))
                    .min()
                    .unwrap_or(winning)
            } else {
                winning
            };
            let policy_path = format!(
                "/sys/devices/system/cpu/cpufreq/policy{policy_cpu}/scaling_max_freq"
            );
            let _ = fs::write(&policy_path, policy_max_Vote.to_string());
            let _ = fs::write(
                "/sys/class/thermal/thermal_message/cpu_limits",
                format!("cpu{policy_cpu} {policy_max_Vote}"),
            );
            // Sync kernel cpufreq-cpu{N} cooling_device state index
            if let Some(cdev_name) = &spec.cooling_name {
                if let Some(kc) = self.kernel_cdevs.get(cdev_name) {
                    let state_idx = if levels.is_empty() || policy_max_Vote >= levels[0] {
                        0
                    } else {
                        levels
                            .iter()
                            .position(|&f| f <= policy_max_Vote)
                            .unwrap_or(levels.len() - 1) as i64
                    };
                    let clamped = state_idx.clamp(0, kc.max_state);
                    let _ = fs::write(&kc.cur_state_path, clamped.to_string());
                }
            }
            return;
        }

        // Dual Xiaomi MCA + ColorOS Oplus fast-charge current actuation
        if spec.name == "thermal_fcc_override" {
            let ua = winning.clamp(500_000, 22_000_000);
            let _ = fs::write(
                "/sys/class/xm_power/charger/charger_thermal/wired_chg_curr",
                ua.to_string(),
            );
            let _ = fs::write(
                "/sys/class/xm_power/charger/charger_thermal/wired_chg_curr2",
                ua.to_string(),
            );
            // Mirror into ColorOS /sys/class/oplus_chg/battery/cool_down (0 = unthrottled >= 15.6A)
            let cool_state = if ua >= 15_600_000 {
                0
            } else if ua >= 10_000_000 {
                2
            } else if ua >= 6_000_000 {
                4
            } else if ua >= 3_000_000 {
                6
            } else {
                8
            };
            let _ = fs::write("/sys/class/oplus_chg/battery/cool_down", cool_state.to_string());
            return;
        }

        // Direct sysfs path actuation
        if let Some(ref path) = spec.sysfs_path {
            if Path::new(path).exists() {
                let _ = fs::write(path, winning.to_string());
            }
        }

        // Standard kernel cooling_device cur_state actuation
        if let Some(ref cdev_name) = spec.cooling_name {
            if let Some(kc) = self.kernel_cdevs.get(cdev_name) {
                let clamped = winning.clamp(0, kc.max_state);
                let _ = fs::write(&kc.cur_state_path, clamped.to_string());
            }
        }
    }

    /// Programs SM8735 Dynamic TTJ (`raw_val = gpu_degC * 1000 + cpu_degC`, e.g. `1105118` ->
    /// `105°C` GPU, `118°C` CPU) across all 6 GPU and 9 CPU TSENS `trip_point_2_temp` nodes.
    pub fn apply_dynamic_ttj(&mut self, raw_val: i32) {
        let gpu_deg = (raw_val / 1000) % 1000;
        let cpu_deg = raw_val % 1000;
        let gpu_mc = gpu_deg * 1000;
        let cpu_mc = cpu_deg * 1000;

        if gpu_mc != self.last_ttj_gpu_mc {
            for z in &self.ttj_gpu_zones {
                let t = if gpu_deg > 0 { gpu_mc } else { z.default_temp_mc };
                let _ = fs::write(&z.trip_path, t.to_string());
            }
            self.last_ttj_gpu_mc = gpu_mc;
        }
        if cpu_mc != self.last_ttj_cpu_mc {
            for z in &self.ttj_cpu_zones {
                let t = if cpu_deg > 0 { cpu_mc } else { z.default_temp_mc };
                let _ = fs::write(&z.trip_path, t.to_string());
            }
            self.last_ttj_cpu_mc = cpu_mc;
        }
    }

    /// Reads AIDL V2 `CoolingDevice` states and returns `(all_matching, changed_devices)`.
    pub fn read_aidl_cooling_devices(
        &mut self,
        filter_type: Option<CoolingType>,
    ) -> (Vec<CoolingDevice>, Vec<CoolingDevice>) {
        let mut names: Vec<String> = self.kernel_cdevs.keys().cloned().collect();
        names.sort();

        let mut out = Vec::new();
        let mut changed = Vec::new();

        for name in names {
            let kc = &self.kernel_cdevs[&name];
            let Some(ctype) = kc.aidl_type else {
                continue;
            };
            let val = fs::read_to_string(&kc.cur_state_path)
                .ok()
                .and_then(|s| s.trim().parse::<i64>().ok())
                .unwrap_or(0);

            let prev = self.last_aidl_cdev_states.insert(name.clone(), val);
            let cd = CoolingDevice {
                cooling_type: ctype,
                name: kc.cdev_type.clone(),
                value: val,
                power_limit_mw: 0,
                power_mw: 0,
                time_window_ms: 0,
            };
            if prev.map_or(false, |p| p != val) {
                changed.push(cd.clone());
            }
            if filter_type.map_or(true, |ft| ft == ctype) {
                out.push(cd);
            }
        }
        (out, changed)
    }

    /// Formats a concise human-readable summary of active cooling targets for `dumpsys`.
    pub fn summary_lines(&self) -> Vec<String> {
        let mut keys = [
            "cpu0",
            "cpu2",
            "cpu5",
            "cpu7",
            "cpu-cluster3",
            "gpu",
            "cdsp",
            "battery",
            "thermal_fcc_override",
            "temp_state",
            "boost_limit",
            "dynamic_ttj",
        ];
        keys.sort();
        let mut lines = Vec::new();
        for k in &keys {
            if let Some(d) = self.logical_devs.get(*k) {
                lines.push(format!(
                    "  {:<22} target={:<10} (def={:<10} votes={} boost={:?})",
                    d.spec.name,
                    d.cur_target,
                    d.spec.def_target,
                    d.votes.len(),
                    d.boost_override
                ));
            }
        }
        lines
    }
}

fn compute_winning_vote(dev: &LogicalCoolingDevice) -> i64 {
    if dev.votes.is_empty() {
        return dev.spec.def_target;
    }
    if dev.spec.select_higher {
        dev.votes.values().copied().max().unwrap_or(dev.spec.def_target)
    } else {
        dev.votes.values().copied().min().unwrap_or(dev.spec.def_target)
    }
}

fn classify_aidl_cooling_type(cdev_type: &str) -> Option<CoolingType> {
    if cdev_type.starts_with("cpufreq-cpu")
        || cdev_type.starts_with("thermal-pause-")
        || cdev_type.starts_with("cpu-cluster")
    {
        Some(CoolingType::Cpu)
    } else if cdev_type == "gpu" {
        Some(CoolingType::Gpu)
    } else if cdev_type == "battery" {
        Some(CoolingType::Battery)
    } else if cdev_type == "cdsp" || cdev_type == "cdsp_hw" {
        Some(CoolingType::Npu)
    } else if cdev_type == "display-fps" || cdev_type == "panel0-backlight" {
        Some(CoolingType::Display)
    } else if cdev_type == "modem_vdd" || cdev_type == "modem_bcl" {
        Some(CoolingType::Modem)
    } else if cdev_type.starts_with("icnss_cdev") {
        Some(CoolingType::Wifi)
    } else {
        None
    }
}

fn read_cpu_policy_frequencies() -> HashMap<u32, Vec<i64>> {
    let mut map = HashMap::new();
    for pol in [0u32, 2, 5, 7] {
        let avail_path = format!(
            "/sys/devices/system/cpu/cpufreq/policy{pol}/scaling_available_frequencies"
        );
        let mut freqs: Vec<i64> = fs::read_to_string(&avail_path)
            .ok()
            .map(|s| {
                s.split_whitespace()
                    .filter_map(|tok| tok.parse::<i64>().ok())
                    .collect()
            })
            .unwrap_or_default();
        let max_path =
            format!("/sys/devices/system/cpu/cpufreq/policy{pol}/cpuinfo_max_freq");
        if let Ok(ms) = fs::read_to_string(&max_path) {
            if let Ok(mf) = ms.trim().parse::<i64>() {
                if !freqs.contains(&mf) {
                    freqs.push(mf);
                }
            }
        }
        freqs.sort_unstable_by(|a, b| b.cmp(a));
        freqs.dedup();
        if !freqs.is_empty() {
            map.insert(pol, freqs);
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vote_arbitration_selects_min_cap_and_max_state() {
        let cap_dev = LogicalCoolingDevice {
            spec: CoolingDeviceSpec {
                name: "cpu7".to_string(),
                cooling_name: None,
                sysfs_path: None,
                def_target: 3_206_400,
                select_higher: false,
            },
            discrete_levels_desc: vec![3_206_400, 2_841_600, 2_400_000],
            cur_target: 3_206_400,
            boost_override: None,
            votes: HashMap::from([
                ("ss".to_string(), 2_841_600),
                ("bcl".to_string(), 1_094_400),
            ]),
        };
        assert_eq!(compute_winning_vote(&cap_dev), 1_094_400);

        let state_dev = LogicalCoolingDevice {
            spec: CoolingDeviceSpec {
                name: "gpu".to_string(),
                cooling_name: None,
                sysfs_path: None,
                def_target: 0,
                select_higher: true,
            },
            discrete_levels_desc: vec![],
            cur_target: 0,
            boost_override: None,
            votes: HashMap::from([("mon1".to_string(), 2), ("mon2".to_string(), 6)]),
        };
        assert_eq!(compute_winning_vote(&state_dev), 6);
    }
}
