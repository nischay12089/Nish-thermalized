//! Configuration manager & multi-path encrypted/plaintext profile loader for
//! POCO F7 (`onyx`, SM8735) running ColorOS 17.
//!
//! Resolves `sconfig` scenario IDs across `/data/vendor/thermal/config/`,
//! `/odm/etc/`, and `/vendor/etc/`, decrypts Xiaomi AES-128-CBC files in memory,
//! fixes ColorOS idle clamping & missing filename aliases (such as
//! `thermal-in-charge.conf` -> `thermal-charge.conf`), and merges optional QTI
//! `/vendor/etc/thermal-engine.conf` rules and `/odm/etc/thermalbreakboostconfig.xml`.

pub mod crypto;
pub mod onyx_presets;
pub mod parser;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use thermal_ffi::{get_system_property, tlog_info, tlog_warn};
use thermal_types::{CoolingDeviceSpec, PerfBreakConfig, PowerMode, ThermalProfile};

use crate::crypto::decode_thermal_config_bytes;
use crate::onyx_presets::{
    builtin_onyx_profile, ensure_base_sensors, onyx_default_cooling_specs,
    onyx_default_sconfig_map,
};
use crate::parser::{
    parse_devices_conf, parse_perf_break_xml, parse_thermal_map, parse_thermal_profile,
};

const SEARCH_DIRS: &[&str] = &[
    "/data/vendor/thermal/config",
    "/odm/etc",
    "/vendor/etc",
];

pub struct ConfigRepository {
    pub sconfig_map: HashMap<i32, String>,
    pub cooling_specs: Vec<CoolingDeviceSpec>,
    pub perf_break_configs: Vec<PerfBreakConfig>,
    /// Preserves persistent `ChronoRule` definitions discovered across loads.
    qti_override_text: Option<String>,
}

impl ConfigRepository {
    /// Initializes the repository from live device files (`/odm/etc`, `/vendor/etc`,
    /// `/data/vendor/thermal/config`) with complete built-in POCO F7 (`onyx`) fallbacks.
    pub fn load_from_device() -> Self {
        let mut sconfig_map = onyx_default_sconfig_map();

        // Determine regional map preference (India vs Global) from SKU/attestation props
        let region_prop = get_system_property("ro.product.name_for_attestation")
            .or_else(|| get_system_property("ro.product.mod_device"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        let prefer_india = region_prop.contains("in") || Path::new("/odm/etc/thermal-map-india.conf").exists();

        let map_candidates = if prefer_india {
            [
                "/data/vendor/thermal/config/thermal-map.conf",
                "/odm/etc/thermal-map-india.conf",
                "/odm/etc/thermal-map-global.conf",
                "/vendor/etc/thermal-map.conf",
            ]
        } else {
            [
                "/data/vendor/thermal/config/thermal-map.conf",
                "/odm/etc/thermal-map-global.conf",
                "/odm/etc/thermal-map-india.conf",
                "/vendor/etc/thermal-map.conf",
            ]
        };

        for mp in &map_candidates {
            if let Ok(raw) = fs::read(mp) {
                if let Ok(txt) = decode_thermal_config_bytes(&raw) {
                    let parsed = parse_thermal_map(&txt);
                    if !parsed.is_empty() {
                        tlog_info!("Loaded {} sconfig mappings from {}", parsed.len(), mp);
                        for (k, v) in parsed {
                            sconfig_map.insert(k, v);
                        }
                        break;
                    }
                }
            }
        }

        // Merge built-in cooling specs with /vendor/etc/thermald-devices.conf
        let mut cooling_specs = onyx_default_cooling_specs();
        if let Ok(raw) = fs::read("/vendor/etc/thermald-devices.conf") {
            if let Ok(txt) = decode_thermal_config_bytes(&raw) {
                for spec in parse_devices_conf(&txt) {
                    if !cooling_specs.iter().any(|c| c.name == spec.name) {
                        cooling_specs.push(spec);
                    }
                }
            }
        }

        // Load /odm/etc/thermalbreakboostconfig.xml for temperature-tiered launch/scroll boosts
        let mut perf_break_configs = Vec::new();
        if let Ok(xml) = fs::read_to_string("/odm/etc/thermalbreakboostconfig.xml") {
            perf_break_configs = parse_perf_break_xml(&xml);
            tlog_info!(
                "Loaded {} PerfBreak configs from /odm/etc/thermalbreakboostconfig.xml",
                perf_break_configs.len()
            );
        }

        // Optional custom /vendor/etc/thermal-engine.conf rules
        let qti_override_text = fs::read("/vendor/etc/thermal-engine.conf")
            .ok()
            .and_then(|raw| decode_thermal_config_bytes(&raw).ok())
            .filter(|txt| txt.contains('['));

        Self {
            sconfig_map,
            cooling_specs,
            perf_break_configs,
            qti_override_text,
        }
    }

    /// Resolves candidate filenames for an `sconfig` entry, fixing ODM naming
    /// gaps such as `thermal-in-charge.conf` -> `thermal-charge.conf`.
    fn candidate_paths(&self, primary_name: &str) -> Vec<PathBuf> {
        let mut names = vec![primary_name.to_string()];
        if let Some(rest) = primary_name.strip_prefix("thermal-in-") {
            names.push(format!("thermal-{rest}"));
            names.push(format!("thermal-gl-{rest}"));
        } else if let Some(rest) = primary_name.strip_prefix("thermal-gl-") {
            names.push(format!("thermal-{rest}"));
            names.push(format!("thermal-in-{rest}"));
        }
        if primary_name.contains("charge") {
            names.push("thermal-charge.conf".to_string());
            names.push("thermal-in-chg-only.conf".to_string());
            names.push("thermal-in-recharge.conf".to_string());
        }

        let mut paths = Vec::new();
        for dir in SEARCH_DIRS {
            for n in &names {
                paths.push(Path::new(dir).join(n));
            }
        }
        paths
    }

    /// Loads and normalizes the `ThermalProfile` for `(sconfig, power_mode)` on ColorOS 17.
    ///
    /// Critical ColorOS 17 adaptation:
    /// In raw HyperOS `thermal-in-normal.conf`, Xiaomi places low-temperature
    /// clamp tiers (`trig 15000` -> GPU state `4`, `trig 25000` -> CPU7 `2.74 GHz`,
    /// CPU2/5 `2.70 GHz`) expecting HyperOS Joyose/PerfService to override them via
    /// `boost` or `cpu_nolimit_temp`. On ColorOS 17, those tiers trap the phone in
    /// throttled clocks (`1.67..2.20 GHz`, GPU state `4`) at `34°C` idle!
    /// In `Balanced` and `HighPerformance` modes (and Gaming), we automatically strip
    /// idle sub-`35°C` CPU/GPU clamp tiers (`trig <= 34500`) so POCO F7 runs at its
    /// full `3.20 GHz` Prime / GPU state `0` when cool and begins smooth progressive
    /// throttling only when skin temperature actually rises (`>= 35..36°C`).
    pub fn load_profile_for_sconfig(&self, sconfig: i32, power_mode: PowerMode) -> ThermalProfile {
        let target_file = self
            .sconfig_map
            .get(&sconfig)
            .cloned()
            .unwrap_or_else(|| "thermal-in-normal.conf".to_string());

        let mut loaded: Option<ThermalProfile> = None;
        for cand in self.candidate_paths(&target_file) {
            if let Ok(raw) = fs::read(&cand) {
                match decode_thermal_config_bytes(&raw) {
                    Ok(txt) => {
                        let fname = cand
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| target_file.clone());
                        let prof = parse_thermal_profile(&txt, &fname, sconfig);
                        loaded = Some(prof);
                        break;
                    }
                    Err(e) => {
                        tlog_warn!("Failed decoding {}: {}", cand.display(), e);
                    }
                }
            }
        }

        let mut profile = loaded.unwrap_or_else(|| {
            tlog_warn!(
                "Using built-in POCO F7 profile for sconfig={} (missing {})",
                sconfig,
                target_file
            );
            builtin_onyx_profile(sconfig)
        });

        ensure_base_sensors(&mut profile);
        normalize_profile_for_coloros(&mut profile, power_mode);

        // Merge any custom /vendor/etc/thermal-engine.conf sections
        if let Some(ref extra) = self.qti_override_text {
            let extra_prof = parse_thermal_profile(extra, "thermal-engine.conf", sconfig);
            profile.virtual_sensors.extend(extra_prof.virtual_sensors);
            profile.monitor_rules.extend(extra_prof.monitor_rules);
            profile.ss_rules.extend(extra_prof.ss_rules);
            profile.pid_rules.extend(extra_prof.pid_rules);
        }

        // Always attach a closed-loop TSENS junction safety PID controller on Prime core
        // (`cpu-2-0-0` -> `cpu7` @ 95°C setpoint) if none was defined in `.conf`.
        if profile.pid_rules.is_empty() {
            profile.pid_rules.push(thermal_types::PidRule {
                name: "COLOROS-PID-PRIME-TJ".to_string(),
                sensor: "cpu-2-0-0".to_string(),
                device: "cpu7".to_string(),
                polling_ms: 1000,
                set_point_mc: 95_000,
                set_point_clr_mc: 88_000,
                p_const: 12.0,
                i_const: 1.5,
                d_const: 2.0,
                err_weight: 1.0,
                i_samples: 5,
                dev_units_per_calc: 115_200,
                freq_scale: 1.0,
                max_limit: None,
            });
        }

        profile
    }
}

/// Adapts raw Xiaomi HyperOS threshold tables to ColorOS 17 scheduler & governor expectations:
/// - In `Balanced` / `HighPerformance` modes, strips sub-`35°C` (`< 35000` mC) pre-clamp tiers
///   on `cpu*`, `cpu-cluster*`, and `gpu` so idle/cool temperatures (`< 35°C`) run unthrottled
///   (`cpu7=3.20 GHz`, `gpu=0`) instead of permanently pinning GPU state `4` at `15°C`.
/// - In `HighPerformance` mode (`high_performance_mode_on=1`), shifts skin `trig`/`clr`
///   thresholds up by `+1500 mC` (`+1.5°C`, capped below `50°C` emergency limits) for sustained
///   peak performance.
/// - In `LowPower` / `SuperEndurance` modes, preserves early efficiency caps (`25°C+`).
pub fn normalize_profile_for_coloros(profile: &mut ThermalProfile, power_mode: PowerMode) {
    let strip_cool_clamps = matches!(power_mode, PowerMode::Balanced | PowerMode::HighPerformance);
    let hp_headroom_mc: i32 = match power_mode {
        PowerMode::HighPerformance => 1500,
        PowerMode::SuperEndurance => -1000,
        _ => 0,
    };

    if strip_cool_clamps {
        // Clean sub-35°C pre-clamps on CPU/GPU SS rules
        profile.ss_rules.retain_mut(|rule| {
            let is_perf_dev = rule.devices.iter().any(|d| {
                d.starts_with("cpu") || d == "gpu"
            });
            if is_perf_dev && !rule.reverse && rule.sensor == "VIRTUAL-SENSOR0" {
                let mut new_trig = Vec::new();
                let mut new_clr = Vec::new();
                let mut new_targets = Vec::new();
                for i in 0..rule.trig.len() {
                    if rule.trig[i] >= 35_000 {
                        let shift = if rule.trig[i] < 48_000 { hp_headroom_mc } else { 0 };
                        new_trig.push(rule.trig[i] + shift);
                        new_clr.push(rule.clr[i] + shift);
                        new_targets.push(rule.targets[i].clone());
                    }
                }
                rule.trig = new_trig;
                rule.clr = new_clr;
                rule.targets = new_targets;
                !rule.trig.is_empty() || rule.qti_set_point.is_some()
            } else {
                true
            }
        });

        // Clean sub-35°C pre-clamps on GPU/NPU Monitor rules (e.g. `trig 15000 -> target 4`)
        profile.monitor_rules.retain_mut(|rule| {
            let is_gpu_or_npu = rule
                .devices
                .iter()
                .any(|d| d == "gpu" || d == "cdsp");
            if is_gpu_or_npu && !rule.reverse && rule.sensor == "VIRTUAL-SENSOR0" {
                let mut new_trig = Vec::new();
                let mut new_clr = Vec::new();
                let mut new_targets = Vec::new();
                for i in 0..rule.trig.len() {
                    if rule.trig[i] >= 35_000 {
                        let shift = if rule.trig[i] < 48_000 { hp_headroom_mc } else { 0 };
                        new_trig.push(rule.trig[i] + shift);
                        new_clr.push(rule.clr[i] + shift);
                        new_targets.push(rule.targets[i].clone());
                    }
                }
                rule.trig = new_trig;
                rule.clr = new_clr;
                rule.targets = new_targets;
                !rule.trig.is_empty()
            } else {
                true
            }
        });
    } else if hp_headroom_mc < 0 {
        // SuperEndurance: tighten thresholds by 1°C above 32°C
        for rule in &mut profile.ss_rules {
            if !rule.reverse && rule.sensor == "VIRTUAL-SENSOR0" {
                for i in 0..rule.trig.len() {
                    if rule.trig[i] > 32_000 {
                        rule.trig[i] += hp_headroom_mc;
                        rule.clr[i] += hp_headroom_mc;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coloros_normalization_removes_15c_gpu_clamp_in_balanced_mode() {
        let raw_normal = r#"
[INDIA-MONITOR-GPU]
algo_type	monitor
sensor	VIRTUAL-SENSOR0
device	gpu
polling	2000
trig	15000	32000	35000	38000	45000
clr	13000	30000	33000	36000	43000
target	4	5	6	8	8
"#;
        let mut prof = parse_thermal_profile(raw_normal, "thermal-in-normal.conf", 0);
        ensure_base_sensors(&mut prof);
        normalize_profile_for_coloros(&mut prof, PowerMode::Balanced);

        let gpu_rule = prof
            .monitor_rules
            .iter()
            .find(|r| r.name == "INDIA-MONITOR-GPU")
            .expect("gpu rule retained");
        // Sub-35°C tiers (15°C -> 4 and 32°C -> 5) stripped; starts cleanly at 35°C
        assert_eq!(gpu_rule.trig, vec![35_000, 38_000, 45_000]);
    }
}
