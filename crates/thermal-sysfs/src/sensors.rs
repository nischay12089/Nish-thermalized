//! Sensor registry: kernel thermal zones, mi_thermald virtual/simulated sensors
//! (`virtual_read_temp`, 3-sample history) and the AIDL `Temperature` /
//! `TemperatureThreshold` view whose thresholds come from the stock QTI HAL tables.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use thermal_ffi::tlog_info;

use thermal_types::{
    SimulatedSensorDef, Temperature, TemperatureThreshold, TemperatureType, ThrottlingSeverity,
    VirtualSensorDef, THROTTLING_SEVERITY_COUNT,
};

const NAN: f32 = f32::NAN;

#[derive(Debug, Clone)]
pub struct SensorSample {
    pub last_mc: i32,
    pub lastx2_mc: i32,
    pub lastx3_mc: i32,
    pub initialized: bool,
}

impl Default for SensorSample {
    fn default() -> Self {
        Self {
            last_mc: 32_000,
            lastx2_mc: 32_000,
            lastx3_mc: 32_000,
            initialized: false,
        }
    }
}

impl SensorSample {
    pub fn push(&mut self, val_mc: i32) {
        if !self.initialized {
            self.last_mc = val_mc;
            self.lastx2_mc = val_mc;
            self.lastx3_mc = val_mc;
            self.initialized = true;
        } else {
            self.lastx3_mc = self.lastx2_mc;
            self.lastx2_mc = self.last_mc;
            self.last_mc = val_mc;
        }
    }
}

#[derive(Debug, Clone)]
enum HalSensorSource {
    /// Maximum across one or more kernel thermal_zone `type` names (millidegrees C -> °C).
    MaxZonesMc(Vec<&'static str>),
    /// Logical virtual/simulated sensor (millidegrees C -> °C).
    VirtualMc(&'static str),
    /// Battery sensor (`/sys/class/power_supply/battery/temp` in 0.1°C, fallback `batt_therm`).
    BatteryTempC,
    /// BCL voltage (`vbat` zone in mV -> V, cold/reverse thresholds).
    BclVoltageV(&'static str),
    /// BCL current (`pm7550ba-ibat-lvl0` zone in mA -> A).
    BclCurrentA(&'static str),
    /// BCL percentage (`socd` zone in % -> 0..100).
    BclPercent(&'static str),
}

#[derive(Debug, Clone)]
struct HalSensorEntry {
    label: &'static str,
    temp_type: TemperatureType,
    source: HalSensorSource,
    hot_thresholds: [f32; THROTTLING_SEVERITY_COUNT],
    cold_thresholds: [f32; THROTTLING_SEVERITY_COUNT],
    positive_logic: bool,
    /// Stock `estimateSeverity` hysteresis in the unit of the reported value.
    hysteresis: f32,
    last_severity: ThrottlingSeverity,
}

pub struct SensorManager {
    /// Kernel `thermal_zone{N}/type` -> `/sys/class/thermal/thermal_zone{N}/temp`
    tz_temp_paths: HashMap<String, PathBuf>,
    /// Kernel `thermal_zone{N}/type` -> zone index `N`
    tz_ids: HashMap<String, usize>,
    /// Simulated file-backed sensors (`BAT_SOC`, `TEMP_AWARE`)
    simulated_defs: HashMap<String, SimulatedSensorDef>,
    /// Virtual formula sensors (`VIRTUAL-SENSOR0`)
    virtual_defs: HashMap<String, VirtualSensorDef>,
    /// 3-sample history per sensor name (in millidegrees C or raw integer units for `BAT_SOC`)
    history: HashMap<String, SensorSample>,
    /// Dynamic polling interval overrides set by `[MONITOR-SENSOR0]`
    /// AIDL-exposed sensors (stock QTI HAL table for SoC id 655)
    hal_entries: Vec<HalSensorEntry>,
    /// Last good reading per virtual-sensor member zone (`generic_read_temp` keeps it on a failed read).
    member_last: HashMap<String, i32>,
    /// Consecutive >10 degC jumps held back per virtual sensor (`virtual_read_temp_v1` retries 3 times).
    glitch_retries: HashMap<String, u8>,
}

impl SensorManager {
    pub fn discover() -> Self {
        let mut tz_temp_paths = HashMap::new();
        let mut tz_ids = HashMap::new();

        if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
            for ent in entries.flatten() {
                let fname = ent.file_name().to_string_lossy().to_string();
                if let Some(id_str) = fname.strip_prefix("thermal_zone") {
                    if let Ok(id) = id_str.parse::<usize>() {
                        let base = ent.path();
                        if let Ok(t) = fs::read_to_string(base.join("type")) {
                            let tz_type = t.trim().to_string();
                            if !tz_type.is_empty() {
                                tz_temp_paths.insert(tz_type.clone(), base.join("temp"));
                                tz_ids.insert(tz_type, id);
                            }
                        }
                    }
                }
            }
        }

        Self {
            tz_temp_paths,
            tz_ids,
            simulated_defs: HashMap::new(),
            virtual_defs: HashMap::new(),
            history: HashMap::new(),
            hal_entries: build_hal_sensor_table(),
            member_last: HashMap::new(),
            glitch_retries: HashMap::new(),
        }
    }

    pub fn zone_count(&self) -> usize {
        self.tz_ids.len()
    }

    /// `true` when `name` is a kernel zone, a configured virtual sensor, or a simulated sensor
    /// (mi_thermald `filter_invalid_tci` check 2: rules on unknown sensors are dropped).
    pub fn has_sensor(&self, name: &str) -> bool {
        self.tz_ids.contains_key(name)
            || self.virtual_defs.contains_key(name)
            || self.simulated_defs.contains_key(name)
    }

    pub fn zone_id(&self, tz_type: &str) -> Option<usize> {
        self.tz_ids.get(tz_type).copied()
    }

    pub fn configure_profile_sensors(
        &mut self,
        simulated: &[SimulatedSensorDef],
        virtuals: &[VirtualSensorDef],
    ) {
        for s in simulated {
            self.simulated_defs.insert(s.name.clone(), s.clone());
        }
        for v in virtuals {
            self.virtual_defs.insert(v.name.clone(), v.clone());
        }
        // Prime initial readings
        self.refresh_virtual_and_simulated();
    }

    pub fn effective_sensor_polling_ms(&self, sensor: &str) -> u32 {
        if let Some(v) = self.virtual_defs.get(sensor) {
            return v.polling_ms;
        }
        if let Some(s) = self.simulated_defs.get(sensor) {
            return s.polling_ms;
        }
        2000
    }

    /// Reads a raw physical thermal zone or special sensor in millidegrees C (or raw units).
    pub fn read_physical_raw(&self, name: &str) -> Option<i32> {
        if name == "battery" {
            // /sys/class/power_supply/battery/temp is tenths of °C; the `battery` zone reports mode=disabled.
            if let Some(tenths) = read_int_file(Path::new("/sys/class/power_supply/battery/temp")) {
                if (-400..=1500).contains(&tenths) {
                    return Some(tenths * 100);
                }
            }
            if let Some(p) = self.tz_temp_paths.get("batt_therm") {
                if let Some(v) = read_int_file(p) {
                    return Some(v);
                }
            }
        }

        if let Some(p) = self.tz_temp_paths.get(name) {
            if let Some(v) = read_int_file(p) {
                // Filter disconnected RF thermistors reporting -273000 mC
                if v <= -200_000 {
                    return None;
                }
                return Some(v);
            }
        }

        // Alias fallback (hyphen vs underscore)
        let alt = if name.contains('-') {
            name.replace('-', "_")
        } else {
            name.replace('_', "-")
        };
        if let Some(p) = self.tz_temp_paths.get(&alt) {
            if let Some(v) = read_int_file(p) {
                if v > -200_000 {
                    return Some(v);
                }
            }
        }
        None
    }

    /// Refreshes all simulated (`BAT_SOC`, `TEMP_AWARE`) and virtual (`VIRTUAL-SENSOR0`)
    /// sensors, updating their 3-sample history. Returns true when a virtual sample was held back as a
    /// glitch: mi_thermald re-reads after `sleep(1)`, so the caller should refresh again in 1 s.
    pub fn refresh_virtual_and_simulated(&mut self) -> bool {
        let mut held = false;
        let sim_list: Vec<SimulatedSensorDef> = self.simulated_defs.values().cloned().collect();
        for sim in sim_list {
            let val = read_int_file(Path::new(&sim.path)).unwrap_or_else(|| {
                if sim.name == "BAT_SOC" { 100 } else { 0 } // mi_thermald's bat_soc_level default
            });
            self.history.entry(sim.name).or_default().push(val);
        }

        let comp = read_int_file(Path::new("/sys/class/thermal/thermal_message/board_sensor_temp_comp")).unwrap_or(0);
        let virt_list: Vec<VirtualSensorDef> = self.virtual_defs.values().cloned().collect();
        for virt in virt_list {
            let mut acc: i64 = 0;
            for (sname, &w) in virt.sensors.iter().zip(virt.weights.iter()) {
                if w == 0 {
                    continue;
                }
                let last = self.member_last.get(sname).copied().unwrap_or(0);
                let mut t = self.read_physical_raw(sname).unwrap_or(last);
                if matches!(t, -40_000 | 125_000 | 0) {
                    // mi_thermald re-reads once when a zone reports an invalid sentinel
                    t = self.read_physical_raw(sname).unwrap_or(t);
                }
                self.member_last.insert(sname.clone(), t);
                acc += w * t as i64;
            }
            if virt.weight_sum == 0 {
                continue;
            }
            let mut temp = (acc / virt.weight_sum) as i32 + virt.compensation_mc + comp;
            if virt.name == SKIN_SENSOR {
                let shells: Vec<Option<i32>> = HORAE_SHELL_ZONES.iter().map(|z| self.read_physical_raw(z)).collect();
                temp = skin_with_shell(temp, &shells);
            }
            let h = self.history.entry(virt.name.clone()).or_default();
            let retries = self.glitch_retries.entry(virt.name.clone()).or_default();
            if is_glitch(temp, h.last_mc, *retries) {
                *retries += 1;
                held = true;
                tlog_info!("{} temp glitch, temp: {temp} last temp: {}, retry count: {retries}", virt.name, h.last_mc);
                continue;
            }
            *retries = 0;
            h.push(temp);
        }
        held
    }

    /// Reads any logical, virtual, simulated, or physical sensor (updating history for physical).
    pub fn read_sensor_mc(&mut self, name: &str) -> i32 {
        if self.virtual_defs.contains_key(name) || self.simulated_defs.contains_key(name) {
            if let Some(h) = self.history.get(name) {
                if h.initialized {
                    return h.last_mc;
                }
            }
            self.refresh_virtual_and_simulated();
            if let Some(h) = self.history.get(name) {
                return h.last_mc;
            }
        }
        let h = self.history.entry(name.to_string()).or_default();
        if let Some(val) = self.tz_temp_paths.get(name).and_then(|p| read_int_file(p)) {
            h.push(val);
        }
        h.last_mc
    }

    /// Returns the 3-tap sample history `(last_temp, lastx2_temp, lastx3_temp)` for SIC/PID/forecast.
    pub fn sensor_history(&mut self, name: &str) -> SensorSample {
        let _ = self.read_sensor_mc(name);
        self.history.get(name).cloned().unwrap_or_default()
    }

    /// Forecasts skin temperature `forecast_seconds` ahead (for AIDL V3 `forecastSkinTemperature`).
    /// `interval_ms` is the real spacing of the skin samples (the voted polling period, 15 s when idle).
    pub fn forecast_skin_temperature_c(&mut self, forecast_seconds: i32, interval_ms: u64) -> f32 {
        let sample = self.sensor_history(SKIN_SENSOR);
        forecast_c(&sample, interval_ms, forecast_seconds)
    }

    fn read_hal_value(&mut self, src: &HalSensorSource) -> Option<f32> {
        match src {
            HalSensorSource::MaxZonesMc(zones) => {
                let mut best: Option<i32> = None;
                for z in zones {
                    if let Some(v) = self.read_physical_raw(z) {
                        best = Some(best.map_or(v, |b| b.max(v)));
                    }
                }
                best.map(|mc| mc as f32 / 1000.0)
            }
            HalSensorSource::VirtualMc(vname) => {
                Some(self.read_sensor_mc(vname) as f32 / 1000.0)
            }
            HalSensorSource::BatteryTempC => {
                self.read_physical_raw("battery").map(|mc| mc as f32 / 1000.0)
            }
            HalSensorSource::BclVoltageV(z) => {
                self.read_physical_raw(z).map(|mv| mv as f32 / 1000.0)
            }
            HalSensorSource::BclCurrentA(z) => {
                self.read_physical_raw(z).map(|ma| ma as f32 / 1000.0)
            }
            HalSensorSource::BclPercent(z) => self.read_physical_raw(z).map(|pct| pct as f32),
        }
    }

    /// Reads all (or filtered by `TemperatureType`) AIDL `Temperature` readings and
    /// returns `(readings, changed_throttling_events)` whenever a sensor's
    /// `ThrottlingSeverity` crosses a threshold.
    pub fn read_aidl_temperatures(
        &mut self,
        filter_type: Option<TemperatureType>,
    ) -> (Vec<Temperature>, Vec<Temperature>) {
        // Virtual sensors come from their last refresh (the engine's polling period): refreshing here
        // re-read the six slow ADC thermistors on every pass, ~8x stock mi_thermald's rate.
        let mut out = Vec::with_capacity(self.hal_entries.len());
        let mut changed = Vec::new();

        for idx in 0..self.hal_entries.len() {
            let entry_type = self.hal_entries[idx].temp_type;
            let src = self.hal_entries[idx].source.clone();
            let Some(val) = self.read_hal_value(&src) else {
                continue;
            };

            let entry = &mut self.hal_entries[idx];
            let new_sev = compute_severity(
                val,
                &entry.hot_thresholds,
                &entry.cold_thresholds,
                entry.positive_logic,
                entry.hysteresis,
                entry.last_severity,
            );
            let sev_changed = new_sev != entry.last_severity;
            entry.last_severity = new_sev;

            let temp = Temperature {
                temp_type: entry_type,
                name: entry.label.to_string(),
                value: val,
                throttling_status: new_sev,
            };

            if sev_changed {
                changed.push(temp.clone());
            }
            if filter_type.map_or(true, |ft| ft == entry_type) {
                out.push(temp);
            }
        }

        (out, changed)
    }

    /// Returns the AIDL `TemperatureThreshold` entries.
    pub fn read_aidl_thresholds(
        &self,
        filter_type: Option<TemperatureType>,
    ) -> Vec<TemperatureThreshold> {
        self.hal_entries
            .iter()
            .filter(|e| filter_type.map_or(true, |ft| ft == e.temp_type))
            .filter(|e| {
                e.hot_thresholds.iter().any(|x| !x.is_nan())
                    || e.cold_thresholds.iter().any(|x| !x.is_nan())
            })
            .map(|e| TemperatureThreshold {
                temp_type: e.temp_type,
                name: e.label.to_string(),
                hot_throttling_thresholds: e.hot_thresholds,
                cold_throttling_thresholds: e.cold_thresholds,
            })
            .collect()
    }
}

/// Stock QTI HAL `estimateSeverity`: scan SHUTDOWN..NONE, applying hysteresis to levels
/// at or below the current one.
fn compute_severity(
    val: f32,
    hot: &[f32; THROTTLING_SEVERITY_COUNT],
    cold: &[f32; THROTTLING_SEVERITY_COUNT],
    positive_logic: bool,
    hysteresis: f32,
    prev: ThrottlingSeverity,
) -> ThrottlingSeverity {
    for lvl in (1..THROTTLING_SEVERITY_COUNT).rev() {
        let gated = lvl <= prev as usize;
        let hit = if positive_logic {
            let t = hot[lvl];
            !t.is_nan() && val >= if gated { t - hysteresis } else { t }
        } else {
            let t = cold[lvl];
            !t.is_nan() && val <= if gated { t + hysteresis } else { t }
        };
        if hit {
            return ThrottlingSeverity::from_index(lvl);
        }
    }
    ThrottlingSeverity::None
}

pub fn read_int_file(path: &Path) -> Option<i32> {
    let s = fs::read_to_string(path).ok()?;
    s.trim().parse::<i32>().ok()
}

/// `[NONE, LIGHT, MODERATE, SEVERE, CRITICAL, EMERGENCY, SHUTDOWN]` with only SEVERE and SHUTDOWN set,
/// as the stock QTI HAL tables define for CPU/GPU/NPU/battery/BCL sensors.
fn sev_shut(severe: f32, shutdown: f32) -> [f32; 7] {
    [NAN, NAN, NAN, severe, NAN, NAN, shutdown]
}

/// Linear forecast over the last two sample intervals (`last` vs `lastx3`), horizon capped at 60 s.
fn forecast_c(sample: &SensorSample, interval_ms: u64, forecast_seconds: i32) -> f32 {
    let interval_s = (interval_ms as f32 / 1000.0).max(0.5);
    let slope_mc_per_s = (sample.last_mc - sample.lastx3_mc) as f32 / (2.0 * interval_s);
    let horizon = forecast_seconds.clamp(0, 60) as f32;
    (sample.last_mc as f32 + slope_mc_per_s * horizon).clamp(0.0, 120_000.0) / 1000.0
}

/// `virtual_read_temp_v1`: a step of more than 10 degC from a non-zero last value is re-sampled up to
/// three times before it is accepted.
fn is_glitch(temp_mc: i32, last_mc: i32, retries: u8) -> bool {
    retries <= 2 && last_mc != 0 && (temp_mc - last_mc).abs() >= 10_001
}

/// mi_thermald's skin estimate, which every profile's rules use.
const SKIN_SENSOR: &str = "VIRTUAL-SENSOR0";
/// ColorOS `horae` writes its shell temperature to `/proc/shell-temp`; the `horae_shell_temp` module
/// mirrors it in these zones (the input of `oplus_ipa_thermal`). Readable as `sysfs_thermal`.
const HORAE_SHELL_ZONES: [&str; 3] = ["shell_front", "shell_frame", "shell_back"];

/// The skin the rules see: the hotter of mi_thermald's formula and horae's shell temperature, so the
/// port never throttles less than either model. Shell readings outside 0..100 degC (horae not running,
/// zone missing) are ignored.
pub fn skin_with_shell(formula_mc: i32, shells_mc: &[Option<i32>]) -> i32 {
    shells_mc.iter().flatten().copied().filter(|t| (1..100_000).contains(t)).fold(formula_mc, i32::max)
}

/// Stock `android.hardware.thermal-service.qti` table for SoC id 655 (`g_soc_therm_map`) plus the
/// common battery / vbat / socd entries every non-automotive target gets. Temperatures in °C.
fn build_hal_sensor_table() -> Vec<HalSensorEntry> {
    let no_cold = [NAN; 7];
    let mut v = Vec::new();
    let mut push = |label: &'static str,
                    temp_type: TemperatureType,
                    source: HalSensorSource,
                    hot: [f32; 7],
                    cold: [f32; 7],
                    positive_logic: bool,
                    hysteresis: f32| {
        v.push(HalSensorEntry {
            label, temp_type, source, hot_thresholds: hot, cold_thresholds: cold,
            positive_logic, hysteresis, last_severity: ThrottlingSeverity::None,
        });
    };
    let silicon = sev_shut(105.0, 125.0);

    const CPUS: [(&str, &str); 8] = [
        ("CPU0", "cpu-0-0-0"), ("CPU1", "cpu-0-1-0"), ("CPU2", "cpu-1-0-0"), ("CPU3", "cpu-1-1-0"),
        ("CPU4", "cpu-1-2-0"), ("CPU5", "cpu-1-3-0"), ("CPU6", "cpu-1-4-0"), ("CPU7", "cpu-2-0-0"),
    ];
    for (label, zone) in CPUS {
        push(label, TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec![zone]), silicon, no_cold, true, 5.0);
    }
    for (label, zone) in [("GPU0", "gpu-0"), ("GPU1", "gpu-1"), ("GPU2", "gpu-2"), ("GPU3", "gpu-3"), ("GPU4", "gpu-4"), ("GPU5", "gpu-5")] {
        push(label, TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec![zone]), silicon, no_cold, true, 5.0);
    }
    // Stock labels (including the nsp3/nsp4 numbering for the HMX zones) are kept as shipped.
    for (label, zone) in [("nsp0", "nsphvx-0"), ("nsp1", "nsphvx-1"), ("nsp3", "nsphmx-0"), ("nsp4", "nsphmx-1")] {
        push(label, TemperatureType::Npu, HalSensorSource::MaxZonesMc(vec![zone]), silicon, no_cold, true, 5.0);
    }

    // Stock skin thresholds for SoC 655 target `sys-therm-3`, which this board does not expose;
    // the mi_thermald skin estimate (`VIRTUAL-SENSOR0`) is used as the skin source instead.
    push("skin", TemperatureType::Skin, HalSensorSource::VirtualMc("VIRTUAL-SENSOR0"),
         [NAN, 48.0, 49.0, 50.0, 60.0, 61.0, 90.0], no_cold, true, 2.0);

    // Reported only (no thresholds, so never a throttling event): horae's own shell temperature.
    push("shell", TemperatureType::Skin, HalSensorSource::MaxZonesMc(HORAE_SHELL_ZONES.to_vec()), [NAN; 7], no_cold, true, 2.0);

    push("battery", TemperatureType::Battery, HalSensorSource::BatteryTempC, sev_shut(80.0, 90.0), no_cold, true, 5.0);
    push("ibat", TemperatureType::BclCurrent, HalSensorSource::BclCurrentA("pm7550ba-ibat-lvl0"), sev_shut(7.0, 9.0), no_cold, true, 0.005);
    push("vbat", TemperatureType::BclVoltage, HalSensorSource::BclVoltageV("vbat"), [NAN; 7], [NAN, NAN, NAN, 3.2, NAN, NAN, 3.0], false, 0.005);
    push("socd", TemperatureType::BclPercentage, HalSensorSource::BclPercent("socd"), sev_shut(90.0, 99.0), no_cold, true, 5.0);

    v
}

#[cfg(test)]
mod skin_tests {
    use super::{forecast_c, is_glitch, skin_with_shell, SensorSample};

    #[test]
    fn forecast_uses_the_real_sample_spacing() {
        let s = SensorSample { last_mc: 40_000, lastx2_mc: 39_000, lastx3_mc: 38_000, ..Default::default() };
        // +2 degC over two 5 s intervals = 0.2 degC/s -> +2 degC in 10 s
        assert!((forecast_c(&s, 5_000, 10) - 42.0).abs() < 1e-3);
        // the same samples 1 s apart are a 5x steeper slope
        assert!((forecast_c(&s, 1_000, 10) - 50.0).abs() < 1e-3);
    }

    #[test]
    fn a_jump_over_10c_is_held_three_times_then_accepted() {
        assert!(is_glitch(48_000, 37_000, 0));
        assert!(is_glitch(26_000, 37_000, 2));
        assert!(!is_glitch(48_000, 37_000, 3));
        assert!(!is_glitch(47_000, 37_000, 0)); // exactly 10 degC is not a glitch
        assert!(!is_glitch(48_000, 0, 0)); // first sample
    }

    #[test]
    fn skin_is_the_hotter_valid_reading() {
        assert_eq!(skin_with_shell(35_000, &[Some(36_700), Some(36_800), None]), 36_800);
        assert_eq!(skin_with_shell(41_000, &[Some(36_700)]), 41_000);
        // horae absent or bogus: the formula alone
        assert_eq!(skin_with_shell(35_000, &[None, Some(0), Some(-273_000), Some(150_000)]), 35_000);
        assert_eq!(skin_with_shell(35_000, &[]), 35_000);
    }
}
