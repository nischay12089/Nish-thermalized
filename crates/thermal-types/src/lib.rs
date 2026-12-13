//! Core domain types for POCO F7 (`onyx`, Snapdragon 8s Gen 4 / SM8735, SoC ID `655`)
//! running ColorOS 17:
//! - Frozen AOSP AIDL `android.hardware.thermal` V2/V3 types (`TemperatureType`,
//!   `ThrottlingSeverity`, `CoolingType`, `Temperature`, `TemperatureThreshold`,
//!   `CoolingDevice`).
//! - ColorOS 17 power modes (`PowerMode`) & Xiaomi `sconfig` scenario IDs (`SconfigScenario`).
//! - Unified thermal configuration & algorithm AST supporting Xiaomi `mi_thermald`
//!   (`simulated`, `Virtual`, `monitor`, `ss`, `sic`, `chrono`, `boost`, `dynamic_ttj`)
//!   and QTI `thermal-engine-v2` (`pid`, `ss`, `monitor`, `virtual`) rules.

/// Frozen AIDL `android.hardware.thermal.TemperatureType` (V2/V3).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemperatureType {
    Unknown = -1,
    Cpu = 0,
    Gpu = 1,
    Battery = 2,
    Skin = 3,
    UsbPort = 4,
    PowerAmplifier = 5,
    BclVoltage = 6,
    BclCurrent = 7,
    BclPercentage = 8,
    Npu = 9,
    Tpu = 10,
    Display = 11,
    Modem = 12,
    Soc = 13,
    Wifi = 14,
    Camera = 15,
    Flashlight = 16,
    Speaker = 17,
    Ambient = 18,
    Pogo = 19,
}

impl TemperatureType {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Self::Cpu,
            1 => Self::Gpu,
            2 => Self::Battery,
            3 => Self::Skin,
            4 => Self::UsbPort,
            5 => Self::PowerAmplifier,
            6 => Self::BclVoltage,
            7 => Self::BclCurrent,
            8 => Self::BclPercentage,
            9 => Self::Npu,
            10 => Self::Tpu,
            11 => Self::Display,
            12 => Self::Modem,
            13 => Self::Soc,
            14 => Self::Wifi,
            15 => Self::Camera,
            16 => Self::Flashlight,
            17 => Self::Speaker,
            18 => Self::Ambient,
            19 => Self::Pogo,
            _ => Self::Unknown,
        }
    }
}

/// Frozen AIDL `android.hardware.thermal.ThrottlingSeverity` (7 levels: `0..=6`).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThrottlingSeverity {
    None = 0,
    Light = 1,
    Moderate = 2,
    Severe = 3,
    Critical = 4,
    Emergency = 5,
    Shutdown = 6,
}

pub const THROTTLING_SEVERITY_COUNT: usize = 7;

impl ThrottlingSeverity {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Light,
            2 => Self::Moderate,
            3 => Self::Severe,
            4 => Self::Critical,
            5 => Self::Emergency,
            6 => Self::Shutdown,
            _ => Self::None,
        }
    }
}

/// Frozen AIDL `android.hardware.thermal.CoolingType` (V2/V3).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CoolingType {
    Fan = 0,
    Battery = 1,
    Cpu = 2,
    Gpu = 3,
    Modem = 4,
    Npu = 5,
    Component = 6,
    Tpu = 7,
    PowerAmplifier = 8,
    Display = 9,
    Speaker = 10,
    Wifi = 11,
    Camera = 12,
    Flashlight = 13,
    UsbPort = 14,
}

impl CoolingType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Fan),
            1 => Some(Self::Battery),
            2 => Some(Self::Cpu),
            3 => Some(Self::Gpu),
            4 => Some(Self::Modem),
            5 => Some(Self::Npu),
            6 => Some(Self::Component),
            7 => Some(Self::Tpu),
            8 => Some(Self::PowerAmplifier),
            9 => Some(Self::Display),
            10 => Some(Self::Speaker),
            11 => Some(Self::Wifi),
            12 => Some(Self::Camera),
            13 => Some(Self::Flashlight),
            14 => Some(Self::UsbPort),
            _ => None,
        }
    }
}

/// AIDL `Temperature` parcelable payload.
#[derive(Debug, Clone)]
pub struct Temperature {
    pub temp_type: TemperatureType,
    pub name: String,
    pub value: f32,
    pub throttling_status: ThrottlingSeverity,
}

/// AIDL `TemperatureThreshold` parcelable payload.
#[derive(Debug, Clone)]
pub struct TemperatureThreshold {
    pub temp_type: TemperatureType,
    pub name: String,
    pub hot_throttling_thresholds: [f32; THROTTLING_SEVERITY_COUNT],
    pub cold_throttling_thresholds: [f32; THROTTLING_SEVERITY_COUNT],
}

/// AIDL V2 `CoolingDevice` parcelable payload.
#[derive(Debug, Clone)]
pub struct CoolingDevice {
    pub cooling_type: CoolingType,
    pub name: String,
    pub value: i64,
    pub power_limit_mw: i64,
    pub power_mw: i64,
    pub time_window_ms: i64,
}

/// ColorOS 17 system power mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    /// Default ColorOS Balanced mode (`high_performance_mode_on=0`, `low_power=0`).
    Balanced,
    /// ColorOS High Performance Mode (`high_performance_mode_on=1`) -> `per-*` profiles (`sconfig 50..61`).
    HighPerformance,
    /// ColorOS Battery Saver / Low Power Mode (`low_power=1`) -> `hp-*` profiles (`sconfig 500..501`).
    LowPower,
    /// ColorOS Super Power Save / Super Endurance Mode (`super_powersave_mode_state=1`) -> strict `hp-*` + power caps.
    SuperEndurance,
}

impl PowerMode {
    /// Maps power mode to `thermalbreakboostconfig.xml` target index (`Target0`, `Target1`, `Target2`).
    pub fn boost_target_index(self) -> usize {
        match self {
            Self::HighPerformance => 0,
            Self::Balanced => 1,
            Self::LowPower | Self::SuperEndurance => 2,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::HighPerformance => "high_performance",
            Self::LowPower => "low_power",
            Self::SuperEndurance => "super_endurance",
        }
    }
}

/// Canonical Xiaomi `sconfig` scenario IDs used across POCO F7 (`onyx`) ODM profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SconfigId(pub i32);

impl SconfigId {
    pub const NORMAL: Self = Self(0);
    pub const HUANJI: Self = Self(1);
    pub const DOLBY_VISION: Self = Self(4);
    pub const PHONE: Self = Self(5);
    pub const NOLIMITS: Self = Self(6);
    pub const CLASS0: Self = Self(7);
    pub const YOUTUBE: Self = Self(8);
    pub const ARVR: Self = Self(9);
    pub const NAVIGATION: Self = Self(10);
    pub const VIDEO: Self = Self(11);
    pub const VIDEOCHAT: Self = Self(14);
    pub const CAMERA: Self = Self(15);
    pub const CAMERA_4K: Self = Self(16);
    pub const TGAME: Self = Self(18);
    pub const MGAME: Self = Self(19);
    pub const YUANSHEN: Self = Self(20);
    pub const XINGTIE: Self = Self(25);
    pub const HIGHFPS: Self = Self(26);
    pub const CHARGE: Self = Self(27);
    pub const PER_NORMAL: Self = Self(50);
    pub const PER_CLASS0: Self = Self(57);
    pub const PER_NAVIGATION: Self = Self(60);
    pub const PER_VIDEO: Self = Self(61);
    pub const HP_NORMAL: Self = Self(500);
    pub const HP_MGAME: Self = Self(501);
    pub const CGAME: Self = Self(700);
    pub const RECHARGE: Self = Self(703);

    pub fn label(self) -> &'static str {
        match self.0 {
            0 => "normal",
            1 => "huanji",
            4 => "dolbyvision",
            5 => "phone",
            6 => "nolimits",
            7 => "class0",
            8 => "youtube",
            9 => "arvr",
            10 => "navigation",
            11 => "video",
            14 => "videochat",
            15 => "camera",
            16 | 17 => "4k",
            18 => "tgame",
            19 => "mgame",
            20 => "yuanshen",
            25 => "xingtie",
            26 | 76 => "highfps",
            27 => "charge",
            50 => "per-normal",
            57 => "per-class0",
            60 => "per-navigation",
            61 => "per-video",
            500 => "hp-normal",
            501 => "hp-mgame",
            700 => "cgame",
            703 => "recharge",
            _ => "custom",
        }
    }
}

/* ============================================================================
 * Unified Thermal Configuration & Algorithm AST
 * ============================================================================ */

/// Simulated file-backed sensor (`[BAT_SOC]`, `[TEMP_AWARE]`).
#[derive(Debug, Clone)]
pub struct SimulatedSensorDef {
    pub name: String,
    pub path: String,
    pub polling_ms: u32,
}

/// Weighted linear combination virtual sensor (`[VIRTUAL-SENSOR0]`).
/// Formula: `sum(weight[i] * sensor_temp_mc[i]) / weight_sum + compensation`.
#[derive(Debug, Clone)]
pub struct VirtualSensorDef {
    pub name: String,
    pub sensors: Vec<String>,
    pub weights: Vec<i64>,
    pub weight_sum: i64,
    pub compensation_mc: i32,
    pub polling_ms: u32,
}

/// Hysteresis Monitor rule (`algo_type monitor`), including normal & `reverse`
/// (low-SOC BCL) modes, multi-device `+`-joined targets, and dynamic sensor-timer
/// target rules (`[MONITOR-SENSOR0]` where `devices == [sensor]`).
#[derive(Debug, Clone)]
pub struct MonitorRule {
    pub name: String,
    pub sensor: String,
    pub devices: Vec<String>,
    pub polling_ms: u32,
    pub trig: Vec<i32>,
    pub clr: Vec<i32>,
    /// Matrix `[tier_idx][device_idx]`.
    pub targets: Vec<Vec<i64>>,
    pub reverse: bool,
}

/// Step-Wise (`algo_type ss`) rule supporting both Xiaomi discrete table stepping
/// (`trig[]` / `clr[]` / `targets[][]` stepping 1 available frequency level per tick)
/// and QTI setpoint-based step-wise (`set_point` / `set_point_clr` / `time_constant`).
#[derive(Debug, Clone)]
pub struct StepWiseRule {
    pub name: String,
    pub sensor: String,
    pub devices: Vec<String>,
    pub polling_ms: u32,
    pub trig: Vec<i32>,
    pub clr: Vec<i32>,
    pub targets: Vec<Vec<i64>>,
    pub reverse: bool,
    pub qti_set_point: Option<(i32, i32, i32)>, // (set_point_mc, set_point_clr_mc, device_max_limit)
}

/// Closed-loop PID controller (`algo_type pid` from `thermal-engine-v2`).
#[derive(Debug, Clone)]
pub struct PidRule {
    pub name: String,
    pub sensor: String,
    pub device: String,
    pub polling_ms: u32,
    pub set_point_mc: i32,
    pub set_point_clr_mc: i32,
    pub p_const: f32,
    pub i_const: f32,
    pub d_const: f32,
    pub err_weight: f32,
    pub i_samples: usize,
    pub dev_units_per_calc: i64,
    pub freq_scale: f32,
    pub max_limit: Option<i64>,
}

/// Xiaomi Smart Incremental Charging (`algo_type sic`) 3-tap incremental PID rule.
#[derive(Debug, Clone)]
pub struct SicRule {
    pub name: String,
    pub sensor: String,
    pub devices: Vec<String>,
    pub polling_ms: u32,
    pub proportion: i32,
    pub trig: Vec<i32>,
    pub clr: Vec<i32>,
    /// Target temperature per tier (`[tier_idx][device_idx]` in millidegrees C).
    pub target_temps: Vec<Vec<i32>>,
    pub ks: Vec<i64>,
    pub ki: Vec<i64>,
    pub kc: Vec<i64>,
    /// Max/min current bounds in mA (multiplied by 1000 -> uA when applied).
    pub max_ma: Vec<i32>,
    pub min_ma: Vec<i32>,
    pub reverse: bool,
}

/// Persistent delayed countdown rule (`algo_type chrono`) surviving `sconfig` switches.
#[derive(Debug, Clone)]
pub struct ChronoRule {
    pub name: String,
    pub sensor: String,
    pub devices: Vec<String>,
    pub polling_ms: u32,
    pub trig: Vec<i32>,
    pub clr: Vec<i32>,
    /// Delay per tier in minutes (`delay_mins * 60` seconds).
    pub delay_mins: Vec<u32>,
    pub targets: Vec<Vec<i64>>,
    pub reverse: bool,
}

/// Complete parsed thermal profile for an active `sconfig` scenario.
#[derive(Debug, Clone, Default)]
pub struct ThermalProfile {
    pub source_name: String,
    pub sconfig: i32,
    pub simulated_sensors: Vec<SimulatedSensorDef>,
    pub virtual_sensors: Vec<VirtualSensorDef>,
    pub monitor_rules: Vec<MonitorRule>,
    pub ss_rules: Vec<StepWiseRule>,
    pub pid_rules: Vec<PidRule>,
    pub sic_rules: Vec<SicRule>,
    pub chrono_rules: Vec<ChronoRule>,
}

/// Cooling device descriptor from `thermald-devices.conf` + built-in POCO F7 nodes.
#[derive(Debug, Clone)]
pub struct CoolingDeviceSpec {
    pub name: String,
    pub cooling_name: Option<String>,
    pub sysfs_path: Option<String>,
    pub def_target: i64,
    /// `true` (`select_higher: 1`): pick maximum vote (higher = stronger throttling state).
    /// `false` (`select_higher: 0`): pick minimum vote (lower = stricter frequency/current cap).
    pub select_higher: bool,
}

/// Temperature-gated boost entry from `/odm/etc/thermalbreakboostconfig.xml` (`PerfBreak`).
#[derive(Debug, Clone)]
pub struct PerfBreakTier {
    pub trig_temp_mc: i32,
    /// `[Target0 (HighPerf), Target1 (Balanced), Target2 (LowPower)]` action spec strings.
    pub targets: [String; 3],
}

#[derive(Debug, Clone)]
pub struct PerfBreakConfig {
    pub hint: i32,
    pub scene: i32,
    pub tiers: Vec<PerfBreakTier>,
}
