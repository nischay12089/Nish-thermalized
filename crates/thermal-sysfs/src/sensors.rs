//! POCO F7 (`onyx`, SM8735, SoC ID `655`) sensor registry, sysfs reader,
//! `VIRTUAL-SENSOR0` 7-zone weighted skin estimator with 3-sample history,
//! ColorOS Horae shell-zone sync, and AIDL `Temperature` / `TemperatureThreshold`
//! severity evaluator.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use thermal_types::{
    SimulatedSensorDef, Temperature, TemperatureThreshold, TemperatureType, ThrottlingSeverity,
    VirtualSensorDef, THROTTLING_SEVERITY_COUNT,
};

const NAN: f32 = f32::NAN;
const CLEAR_HYSTERESIS_C: f32 = 2.0;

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
    dynamic_polling_ms: HashMap<String, u32>,
    /// AIDL HAL exposed sensors for POCO F7 (`onyx`, SM8735)
    hal_entries: Vec<HalSensorEntry>,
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
            dynamic_polling_ms: HashMap::new(),
            hal_entries: build_onyx_hal_sensor_table(),
        }
    }

    pub fn zone_count(&self) -> usize {
        self.tz_ids.len()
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

    pub fn set_dynamic_sensor_polling(&mut self, sensor: &str, polling_ms: u32) -> bool {
        let clamped = polling_ms.clamp(500, 30_000);
        let prev = self.dynamic_polling_ms.insert(sensor.to_string(), clamped);
        prev != Some(clamped)
    }

    pub fn effective_sensor_polling_ms(&self, sensor: &str) -> u32 {
        if let Some(&p) = self.dynamic_polling_ms.get(sensor) {
            return p;
        }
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
            // Prefer /sys/class/power_supply/battery/temp (tenths of °C -> mC) because
            // thermal_zone53 (`battery`) on ColorOS onyx has mode=disabled.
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
    /// sensors, updating their 3-sample ring history and syncing ColorOS Horae nodes.
    pub fn refresh_virtual_and_simulated(&mut self) {
        let sim_list: Vec<SimulatedSensorDef> = self.simulated_defs.values().cloned().collect();
        for sim in sim_list {
            let val = read_int_file(Path::new(&sim.path)).unwrap_or_else(|| {
                if sim.name == "BAT_SOC" { 50 } else { 0 }
            });
            self.history.entry(sim.name).or_default().push(val);
        }

        let virt_list: Vec<VirtualSensorDef> = self.virtual_defs.values().cloned().collect();
        for virt in virt_list {
            let mut acc: i64 = 0;
            let mut valid_any = false;
            for (sname, &w) in virt.sensors.iter().zip(virt.weights.iter()) {
                if let Some(t) = self.read_physical_raw(sname) {
                    acc += w * (t as i64);
                    valid_any = true;
                }
            }
            let computed_mc = if valid_any && virt.weight_sum != 0 {
                ((acc / virt.weight_sum) as i32) + virt.compensation_mc
            } else {
                self.read_physical_raw("quiet_therm").unwrap_or(34_000)
            };
            let clamped_mc = computed_mc.clamp(0, 125_000);
            self.history
                .entry(virt.name.clone())
                .or_default()
                .push(clamped_mc);

            if virt.name == "VIRTUAL-SENSOR0" {
                self.sync_coloros_horae_skin(clamped_mc);
            }
        }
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
        let val = self.read_physical_raw(name).unwrap_or(34_000);
        self.history.entry(name.to_string()).or_default().push(val);
        val
    }

    /// Returns the 3-tap sample history `(last_temp, lastx2_temp, lastx3_temp)` for SIC/PID/forecast.
    pub fn sensor_history(&mut self, name: &str) -> SensorSample {
        let _ = self.read_sensor_mc(name);
        self.history.get(name).cloned().unwrap_or_default()
    }

    /// Forecasts skin temperature `forecast_seconds` ahead (for AIDL V3 `forecastSkinTemperature`).
    pub fn forecast_skin_temperature_c(&mut self, forecast_seconds: i32) -> f32 {
        let sample = self.sensor_history("VIRTUAL-SENSOR0");
        let poll_s = (self.effective_sensor_polling_ms("VIRTUAL-SENSOR0") as f32 / 1000.0).max(0.5);
        // Smoothed slope in mC/sec over 2 polling intervals
        let slope_mc_per_s = (sample.last_mc - sample.lastx3_mc) as f32 / (2.0 * poll_s);
        let horizon = (forecast_seconds.clamp(0, 60)) as f32;
        let predicted_mc = (sample.last_mc as f32 + slope_mc_per_s * horizon).clamp(0.0, 120_000.0);
        predicted_mc / 1000.0
    }

    /// Syncs `VIRTUAL-SENSOR0` into Xiaomi `board_sensor_temp` and ColorOS Horae `shell_*`
    /// `emul_temp` nodes if writable so ColorOS `horae` and `ThermalManagerService` stay aligned.
    fn sync_coloros_horae_skin(&self, skin_mc: i32) {
        let s = skin_mc.to_string();
        let _ = fs::write("/sys/class/thermal/thermal_message/board_sensor_temp", &s);
        for shell in &["shell_front", "shell_frame", "shell_back"] {
            if let Some(&id) = self.tz_ids.get(*shell) {
                let emul = format!("/sys/class/thermal/thermal_zone{id}/emul_temp");
                if Path::new(&emul).exists() {
                    let _ = fs::write(emul, &s);
                }
            }
        }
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
        self.refresh_virtual_and_simulated();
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

    /// Returns static AIDL `TemperatureThreshold` entries for POCO F7 (`onyx`, SM8735).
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

fn compute_severity(
    val: f32,
    hot: &[f32; THROTTLING_SEVERITY_COUNT],
    cold: &[f32; THROTTLING_SEVERITY_COUNT],
    positive_logic: bool,
    prev: ThrottlingSeverity,
) -> ThrottlingSeverity {
    let mut sev_idx = 0usize;
    if positive_logic {
        for i in (1..THROTTLING_SEVERITY_COUNT).rev() {
            let th = hot[i];
            if th.is_nan() {
                continue;
            }
            let eff = if (prev as usize) >= i {
                th - CLEAR_HYSTERESIS_C.min(th * 0.05)
            } else {
                th
            };
            if val >= eff {
                sev_idx = i;
                break;
            }
        }
    } else {
        for i in (1..THROTTLING_SEVERITY_COUNT).rev() {
            let th = cold[i];
            if th.is_nan() {
                continue;
            }
            let eff = if (prev as usize) >= i { th + 0.05 } else { th };
            if val <= eff {
                sev_idx = i;
                break;
            }
        }
    }
    ThrottlingSeverity::from_index(sev_idx)
}

pub fn read_int_file(path: &Path) -> Option<i32> {
    let s = fs::read_to_string(path).ok()?;
    s.trim().parse::<i32>().ok()
}

fn hot_4(sev: f32, crit: f32, emerg: f32, shut: f32) -> [f32; 7] {
    [NAN, NAN, NAN, sev, crit, emerg, shut]
}

fn build_onyx_hal_sensor_table() -> Vec<HalSensorEntry> {
    let no_cold = [NAN; 7];
    let cpu_hot = hot_4(95.0, 105.0, 115.0, 125.0);
    let gpu_hot = hot_4(95.0, 105.0, 115.0, 125.0);
    let npu_hot = hot_4(95.0, 105.0, 115.0, 125.0);
    let skin_hot = [NAN, 39.0, 42.0, 45.0, 48.0, 51.0, 90.0];

    let mut v = Vec::new();
    let mut push = |label: &'static str,
                    temp_type: TemperatureType,
                    source: HalSensorSource,
                    hot_thresholds: [f32; 7],
                    cold_thresholds: [f32; 7],
                    positive_logic: bool| {
        v.push(HalSensorEntry {
            label,
            temp_type,
            source,
            hot_thresholds,
            cold_thresholds,
            positive_logic,
            last_severity: ThrottlingSeverity::None,
        });
    };

    // 8 Logical CPU cores mapped to exact SM8735 TSENS zones on POCO F7 (onyx)
    push("CPU0", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-0-0-0"]), cpu_hot, no_cold, true);
    push("CPU1", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-0-1-0"]), cpu_hot, no_cold, true);
    push("CPU2", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-1-0-0", "cpu-1-0-1"]), cpu_hot, no_cold, true);
    push("CPU3", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-1-1-0", "cpu-1-1-1"]), cpu_hot, no_cold, true);
    push("CPU4", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-1-2-0", "cpu-1-2-1"]), cpu_hot, no_cold, true);
    push("CPU5", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-1-3-0", "cpu-1-3-1"]), cpu_hot, no_cold, true);
    push("CPU6", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-1-4-0", "cpu-1-4-1"]), cpu_hot, no_cold, true);
    push("CPU7", TemperatureType::Cpu, HalSensorSource::MaxZonesMc(vec!["cpu-2-0-0", "cpu-2-0-1", "cpu-2-0-2"]), cpu_hot, no_cold, true);

    // 6 GPU TSENS zones (`gpu-0..5` on SM8735)
    push("GPU0", TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec!["gpu-0"]), gpu_hot, no_cold, true);
    push("GPU1", TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec!["gpu-1"]), gpu_hot, no_cold, true);
    push("GPU2", TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec!["gpu-2"]), gpu_hot, no_cold, true);
    push("GPU3", TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec!["gpu-3"]), gpu_hot, no_cold, true);
    push("GPU4", TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec!["gpu-4"]), gpu_hot, no_cold, true);
    push("GPU5", TemperatureType::Gpu, HalSensorSource::MaxZonesMc(vec!["gpu-5"]), gpu_hot, no_cold, true);

    // 4 NPU HVX/HMX TSENS zones (`nsphvx-0..1`, `nsphmx-0..1`)
    push("nsp0", TemperatureType::Npu, HalSensorSource::MaxZonesMc(vec!["nsphvx-0"]), npu_hot, no_cold, true);
    push("nsp1", TemperatureType::Npu, HalSensorSource::MaxZonesMc(vec!["nsphvx-1"]), npu_hot, no_cold, true);
    push("nsp2", TemperatureType::Npu, HalSensorSource::MaxZonesMc(vec!["nsphmx-0"]), npu_hot, no_cold, true);
    push("nsp3", TemperatureType::Npu, HalSensorSource::MaxZonesMc(vec!["nsphmx-1"]), npu_hot, no_cold, true);

    // Skin (`skin` + `VIRTUAL-SENSOR0` backed by calibrated 7-zone weighted formula)
    push("skin", TemperatureType::Skin, HalSensorSource::VirtualMc("VIRTUAL-SENSOR0"), skin_hot, no_cold, true);
    push("VIRTUAL-SENSOR0", TemperatureType::Skin, HalSensorSource::VirtualMc("VIRTUAL-SENSOR0"), skin_hot, no_cold, true);

    // Battery & BCL
    push("battery", TemperatureType::Battery, HalSensorSource::BatteryTempC, hot_4(48.0, 55.0, 60.0, 80.0), no_cold, true);
    push("batt_therm", TemperatureType::Battery, HalSensorSource::MaxZonesMc(vec!["batt_therm"]), hot_4(48.0, 55.0, 60.0, 80.0), no_cold, true);
    push("vbat", TemperatureType::BclVoltage, HalSensorSource::BclVoltageV("vbat"), [NAN; 7], [NAN, NAN, NAN, 3.2, NAN, NAN, 3.0], false);
    push("ibat", TemperatureType::BclCurrent, HalSensorSource::BclCurrentA("pm7550ba-ibat-lvl0"), hot_4(9.0, 10.0, 11.0, 11.5), no_cold, true);
    push("socd", TemperatureType::BclPercentage, HalSensorSource::BclPercent("socd"), hot_4(90.0, 95.0, 98.0, 99.0), no_cold, true);

    // Board / Subsystem sensors
    push("conn_therm", TemperatureType::UsbPort, HalSensorSource::MaxZonesMc(vec!["conn_therm"]), hot_4(52.0, 58.0, 65.0, 90.0), no_cold, true);
    push("conn_therm2", TemperatureType::UsbPort, HalSensorSource::MaxZonesMc(vec!["conn_therm2"]), hot_4(52.0, 58.0, 65.0, 90.0), no_cold, true);
    push("pa_therm0", TemperatureType::PowerAmplifier, HalSensorSource::MaxZonesMc(vec!["pa_therm0"]), hot_4(55.0, 62.0, 70.0, 95.0), no_cold, true);
    push("pa_therm1", TemperatureType::PowerAmplifier, HalSensorSource::MaxZonesMc(vec!["pa_therm1"]), hot_4(55.0, 62.0, 70.0, 95.0), no_cold, true);
    push("display_therm", TemperatureType::Display, HalSensorSource::MaxZonesMc(vec!["display_therm"]), hot_4(48.0, 52.0, 58.0, 85.0), no_cold, true);
    push("wifi_therm", TemperatureType::Wifi, HalSensorSource::MaxZonesMc(vec!["wifi_therm"]), hot_4(50.0, 55.0, 62.0, 90.0), no_cold, true);
    push("flash_therm", TemperatureType::Flashlight, HalSensorSource::MaxZonesMc(vec!["flash_therm"]), hot_4(60.0, 65.0, 75.0, 95.0), no_cold, true);
    push("camera-0", TemperatureType::Camera, HalSensorSource::MaxZonesMc(vec!["camera-0"]), cpu_hot, no_cold, true);
    push("camera-1", TemperatureType::Camera, HalSensorSource::MaxZonesMc(vec!["camera-1"]), cpu_hot, no_cold, true);
    push("mdmss-0", TemperatureType::Modem, HalSensorSource::MaxZonesMc(vec!["mdmss-0"]), hot_4(95.0, 102.0, 110.0, 125.0), no_cold, true);
    push("mdmss-1", TemperatureType::Modem, HalSensorSource::MaxZonesMc(vec!["mdmss-1"]), hot_4(95.0, 102.0, 110.0, 125.0), no_cold, true);
    push("mdmss-2", TemperatureType::Modem, HalSensorSource::MaxZonesMc(vec!["mdmss-2"]), hot_4(95.0, 102.0, 110.0, 125.0), no_cold, true);
    push("mdmss-3", TemperatureType::Modem, HalSensorSource::MaxZonesMc(vec!["mdmss-3"]), hot_4(95.0, 102.0, 110.0, 125.0), no_cold, true);
    push("aoss-0", TemperatureType::Soc, HalSensorSource::MaxZonesMc(vec!["aoss-0"]), cpu_hot, no_cold, true);
    push("aoss-1", TemperatureType::Soc, HalSensorSource::MaxZonesMc(vec!["aoss-1"]), cpu_hot, no_cold, true);
    push("cpuss-0-0", TemperatureType::Soc, HalSensorSource::MaxZonesMc(vec!["cpuss-0-0"]), cpu_hot, no_cold, true);
    push("cpuss-0-1", TemperatureType::Soc, HalSensorSource::MaxZonesMc(vec!["cpuss-0-1"]), cpu_hot, no_cold, true);
    push("ddr-0", TemperatureType::Soc, HalSensorSource::MaxZonesMc(vec!["ddr-0"]), cpu_hot, no_cold, true);
    push("video", TemperatureType::Soc, HalSensorSource::MaxZonesMc(vec!["video"]), cpu_hot, no_cold, true);

    v
}
