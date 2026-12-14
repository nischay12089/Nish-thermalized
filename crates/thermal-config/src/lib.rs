//! Thermal configuration loading, mirroring mi_thermald (`main.c` map selection,
//! `config.c` `thermal_switch_config`). Profiles are loaded verbatim: no thresholds are
//! rewritten, no built-in profiles are invented.

pub mod crypto;
pub mod devices_conf;
pub mod map;
pub mod profile;

use std::collections::HashMap;
use std::fs;

use thermal_ffi::{get_system_property, tlog_info, tlog_warn};
use thermal_types::{CoolingDeviceSpec, ThermalProfile};

use crate::crypto::decode_thermal_config_bytes;

/// mi_thermald resolves config files in this order (`thermal_switch_config`).
const CONFIG_DIRS: [&str; 3] = ["/data/vendor/thermal/config", "/odm/etc", "/vendor/etc"];
const GLOBAL_MODE_FILE: &str = "/data/vendor/thermal/thermal-global-mode";
const BACKUP_CONFIG: &str = "thermal-backup.conf";

pub struct ConfigRepository {
    pub sconfig_map: HashMap<i32, String>,
    pub cooling_specs: Vec<CoolingDeviceSpec>,
}

fn read_decoded(path: &str) -> Option<String> {
    decode_thermal_config_bytes(&fs::read(path).ok()?).ok()
}

impl ConfigRepository {
    pub fn load_from_device() -> Self {
        Self {
            sconfig_map: load_sconfig_map(),
            cooling_specs: read_decoded("/vendor/etc/thermald-devices.conf")
                .map(|t| devices_conf::parse_devices_conf(&t))
                .unwrap_or_default(),
        }
    }

    /// Finds `name` in the data/odm/vendor config dirs. ColorOS adaptation: the ODM map names
    /// files `thermal-in-X.conf`/`thermal-gl-X.conf`, but some (e.g. `charge`) ship only as
    /// `thermal-X.conf`, so that spelling is tried last.
    fn resolve(name: &str) -> Option<String> {
        let plain = name
            .strip_prefix("thermal-in-")
            .or_else(|| name.strip_prefix("thermal-gl-"))
            .map(|r| format!("thermal-{r}"));
        [Some(name.to_string()), plain]
            .into_iter()
            .flatten()
            .flat_map(|n| CONFIG_DIRS.iter().map(move |d| format!("{d}/{n}")))
            .find(|p| fs::metadata(p).is_ok())
    }

    fn load_file(&self, name: &str, sconfig: i32) -> Option<ThermalProfile> {
        let path = Self::resolve(name)?;
        let Some(text) = read_decoded(&path) else {
            tlog_warn!("cannot decode {path}");
            return None;
        };
        let p = profile::parse_thermal_profile(&text, &path, sconfig);
        let rules = p.monitor_rules.len() + p.ss_rules.len() + p.sic_rules.len();
        (rules > 0).then_some(p)
    }

    /// Profile of the `thermal-global-mode` scenario. mi_thermald loads it at startup: the sensors
    /// it defines (`VIRTUAL-SENSOR0`, `BAT_SOC`, ...) stay registered across every `sconfig` switch,
    /// because the per-scenario files carry rules only.
    pub fn load_global_profile(&self) -> Option<ThermalProfile> {
        let mode = fs::read_to_string(GLOBAL_MODE_FILE)
            .ok()
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(0);
        self.sconfig_map.get(&mode).and_then(|n| self.load_file(n, mode))
    }

    /// `thermal_switch_config`: mapped file -> `thermal-global-mode` file -> `thermal-backup.conf`.
    /// `None` means keep the currently active profile.
    pub fn load_profile_for_sconfig(&self, sconfig: i32) -> Option<ThermalProfile> {
        let global_mode = fs::read_to_string(GLOBAL_MODE_FILE)
            .ok()
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(0);
        for sc in [sconfig, global_mode] {
            if let Some(p) = self.sconfig_map.get(&sc).and_then(|n| self.load_file(n, sc)) {
                return Some(p);
            }
            tlog_warn!("no usable config for sconfig {sc}");
        }
        self.load_file(BACKUP_CONFIG, sconfig)
    }
}

/// `main.c` map selection: region map (`ro.boot.hwversion`) -> default map; then the
/// `/data/vendor/thermal/config/<map file>` override wins when present, with the default map as
/// the fallback if the override yields nothing (`parse_thermal_map(0)` then `(1)`).
fn load_sconfig_map() -> HashMap<i32, String> {
    let hw = get_system_property("ro.boot.hwversion").unwrap_or_else(|| "unknown".into());
    let probe = |file: &str| ["/vendor/etc", "/odm/etc"].iter().map(|d| format!("{d}/{file}")).find(|p| fs::metadata(p).is_ok());
    let region_file = ["/odm/etc/thermal-region-map.conf", "/vendor/etc/thermal-region-map.conf"]
        .iter()
        .find(|p| fs::metadata(p).is_ok())
        .and_then(|p| read_decoded(p))
        .and_then(|t| map::region_map_file(&t, &hw, |f| probe(f).is_some()));

    let (base_path, data_name) = match &region_file {
        Some(f) => (probe(f), f.clone()),
        None => (
            ["/odm/etc/thermal-odm-map.conf", "/vendor/etc/thermal-odm-map.conf", "/vendor/etc/thermal-map.conf"]
                .iter()
                .find(|p| fs::metadata(p).is_ok())
                .map(|p| p.to_string()),
            map::DEFAULT_MAP.to_string(),
        ),
    };
    let parse = |path: &str| read_decoded(path).map(|t| map::parse_thermal_map(&t)).filter(|m| !m.is_empty());
    let data_path = map::data_map_path(&data_name);
    let (path, m) = parse(&data_path)
        .map(|m| (data_path.clone(), m))
        .or_else(|| base_path.as_deref().and_then(|p| parse(p).map(|m| (p.to_string(), m))))
        .unwrap_or_default();
    if m.is_empty() {
        tlog_warn!("no thermal map found (hwversion={hw})");
    } else {
        tlog_info!("thermal map {path} (hwversion={hw}, region_file={region_file:?}): {} entries", m.len());
    }
    m
}
