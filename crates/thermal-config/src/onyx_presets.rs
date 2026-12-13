//! Built-in POCO F7 (`onyx`, Snapdragon 8s Gen 4 / SM8735, SoC ID `655`)
//! default virtual sensors, cooling device definitions, `sconfig` map, and
//! ColorOS-tuned fallback profiles.

use std::collections::HashMap;
use thermal_types::{
    CoolingDeviceSpec, MonitorRule, SimulatedSensorDef, ThermalProfile, VirtualSensorDef,
};

use crate::parser::parse_thermal_profile;

/// Factory-calibrated POCO F7 (`onyx`) base sensors (`BAT_SOC`, `TEMP_AWARE`,
/// `VIRTUAL-SENSOR0`, and dynamic timer `[MONITOR-SENSOR0]`).
pub fn onyx_base_sensors() -> (
    Vec<SimulatedSensorDef>,
    Vec<VirtualSensorDef>,
    MonitorRule,
) {
    let sim = vec![
        SimulatedSensorDef {
            name: "BAT_SOC".to_string(),
            path: "/sys/class/power_supply/battery/capacity".to_string(),
            polling_ms: 10_000,
        },
        SimulatedSensorDef {
            name: "TEMP_AWARE".to_string(),
            path: "/sys/class/power_debug/temp_aware".to_string(),
            polling_ms: 10_000,
        },
    ];

    let virt = vec![VirtualSensorDef {
        name: "VIRTUAL-SENSOR0".to_string(),
        sensors: vec![
            "battery".to_string(),
            "pa_therm0".to_string(),
            "pa_therm1".to_string(),
            "quiet_therm".to_string(),
            "charger_therm".to_string(),
            "wifi_therm".to_string(),
            "cpu_therm".to_string(),
        ],
        weights: vec![242, 424, -165, 715, -228, 222, -268],
        weight_sum: 1000,
        compensation_mc: 1034,
        polling_ms: 1000,
    }];

    let dynamic_sensor_timer = MonitorRule {
        name: "MONITOR-SENSOR0".to_string(),
        sensor: "VIRTUAL-SENSOR0".to_string(),
        devices: vec!["VIRTUAL-SENSOR0".to_string()],
        polling_ms: 1000,
        trig: vec![25_000, 30_000, 35_000],
        clr: vec![15_000, 25_000, 32_000],
        targets: vec![vec![10_000], vec![5_000], vec![1_000]],
        reverse: false,
    };

    (sim, virt, dynamic_sensor_timer)
}

/// Complete POCO F7 (`onyx`) cooling device table merging `/vendor/etc/thermald-devices.conf`
/// with SM8735 CPU policy caps (`policy0/2/5/7`) and ColorOS `oplus_chg` nodes.
pub fn onyx_default_cooling_specs() -> Vec<CoolingDeviceSpec> {
    vec![
        // CPU cluster max frequency policies (select_higher = false -> lowest kHz cap wins)
        CoolingDeviceSpec {
            name: "cpu0".to_string(),
            cooling_name: Some("cpufreq-cpu0".to_string()),
            sysfs_path: Some("/sys/devices/system/cpu/cpufreq/policy0/scaling_max_freq".to_string()),
            def_target: 2_016_000,
            select_higher: false,
        },
        CoolingDeviceSpec {
            name: "cpu2".to_string(),
            cooling_name: Some("cpufreq-cpu2".to_string()),
            sysfs_path: Some("/sys/devices/system/cpu/cpufreq/policy2/scaling_max_freq".to_string()),
            def_target: 3_014_400,
            select_higher: false,
        },
        CoolingDeviceSpec {
            name: "cpu3".to_string(),
            cooling_name: Some("cpufreq-cpu2".to_string()),
            sysfs_path: Some("/sys/devices/system/cpu/cpufreq/policy2/scaling_max_freq".to_string()),
            def_target: 3_014_400,
            select_higher: false,
        },
        CoolingDeviceSpec {
            name: "cpu4".to_string(),
            cooling_name: Some("cpufreq-cpu2".to_string()),
            sysfs_path: Some("/sys/devices/system/cpu/cpufreq/policy2/scaling_max_freq".to_string()),
            def_target: 3_014_400,
            select_higher: false,
        },
        CoolingDeviceSpec {
            name: "cpu5".to_string(),
            cooling_name: Some("cpufreq-cpu5".to_string()),
            sysfs_path: Some("/sys/devices/system/cpu/cpufreq/policy5/scaling_max_freq".to_string()),
            def_target: 2_803_200,
            select_higher: false,
        },
        CoolingDeviceSpec {
            name: "cpu7".to_string(),
            cooling_name: Some("cpufreq-cpu7".to_string()),
            sysfs_path: Some("/sys/devices/system/cpu/cpufreq/policy7/scaling_max_freq".to_string()),
            def_target: 3_206_400,
            select_higher: false,
        },
        // Cluster LMH & per-core thermal pause cooling devices
        CoolingDeviceSpec {
            name: "cpu-cluster0".to_string(),
            cooling_name: Some("cpu-cluster0".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "cpu-cluster1".to_string(),
            cooling_name: Some("cpu-cluster1".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "cpu-cluster2".to_string(),
            cooling_name: Some("cpu-cluster2".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "cpu-cluster3".to_string(),
            cooling_name: Some("cpu-cluster3".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu0".to_string(),
            cooling_name: Some("pause-cpu0".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu1".to_string(),
            cooling_name: Some("pause-cpu1".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu2".to_string(),
            cooling_name: Some("pause-cpu2".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu3".to_string(),
            cooling_name: Some("pause-cpu3".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu4".to_string(),
            cooling_name: Some("pause-cpu4".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu5".to_string(),
            cooling_name: Some("pause-cpu5".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu6".to_string(),
            cooling_name: Some("pause-cpu6".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "hotplug_cpu7".to_string(),
            cooling_name: Some("pause-cpu7".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        // GPU, NPU/CDSP, Display, Battery & Dual-Charger
        CoolingDeviceSpec {
            name: "gpu".to_string(),
            cooling_name: Some("gpu".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "cdsp".to_string(),
            cooling_name: Some("cdsp".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "battery".to_string(),
            cooling_name: Some("battery".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "display-fps".to_string(),
            cooling_name: Some("display-fps".to_string()),
            sysfs_path: None,
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "thermal_fcc_override".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/xm_power/charger/charger_thermal/wired_chg_curr".to_string()),
            def_target: 22_000_000,
            select_higher: false,
        },
        CoolingDeviceSpec {
            name: "thermal_fcc_override2".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/xm_power/charger/charger_thermal/wired_chg_curr2".to_string()),
            def_target: 22_000_000,
            select_higher: false,
        },
        // Virtual / thermal_message nodes
        CoolingDeviceSpec {
            name: "boost_limit".to_string(),
            cooling_name: None,
            sysfs_path: None, // internal memory gate read by Boost controller
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "temp_state".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/temp_state".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "thermal_max_brightness".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/thermal_max_brightness".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "modem_limit".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/modem_limit".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "modem_level".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/modem_level".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "wifi_limit".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/wifi_limit".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "market_download_limit".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/market_download_limit".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "voice_limit".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/voice_limit".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "dynamic_ttj".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/dynamic_tj".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "torch_level".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/torch_level".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "super_hdr".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/super_hdr".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "cloud_game".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/thermal_message/cloud_game".to_string()),
            def_target: 0,
            select_higher: true,
        },
        CoolingDeviceSpec {
            name: "power_level".to_string(),
            cooling_name: None,
            sysfs_path: Some("/sys/class/thermal/power_save/power_level".to_string()),
            def_target: 100_000_000,
            select_higher: true,
        },
    ]
}

/// Default `sconfig` -> ODM filename table for POCO F7 (`onyx` India/Global).
pub fn onyx_default_sconfig_map() -> HashMap<i32, String> {
    let entries = [
        (0, "thermal-in-normal.conf"),
        (1, "thermal-in-huanji.conf"),
        (4, "thermal-in-video.conf"),
        (5, "thermal-in-phone.conf"),
        (6, "thermal-in-nolimits.conf"),
        (7, "thermal-in-class0.conf"),
        (8, "thermal-in-video.conf"),
        (9, "thermal-in-arvr.conf"),
        (10, "thermal-in-navigation.conf"),
        (11, "thermal-in-video.conf"),
        (14, "thermal-in-videochat.conf"),
        (15, "thermal-in-camera.conf"),
        (16, "thermal-in-4k.conf"),
        (17, "thermal-in-4k.conf"),
        (18, "thermal-in-tgame.conf"),
        (19, "thermal-in-mgame.conf"),
        (20, "thermal-in-yuanshen.conf"),
        (25, "thermal-in-xingtie.conf"),
        (26, "thermal-in-highfps.conf"),
        (27, "thermal-charge.conf"),
        (50, "thermal-in-per-normal.conf"),
        (57, "thermal-in-per-class0.conf"),
        (60, "thermal-in-per-normal.conf"),
        (61, "thermal-in-per-video.conf"),
        (76, "thermal-in-highfps.conf"),
        (500, "thermal-in-hp-normal.conf"),
        (501, "thermal-in-hp-mgame.conf"),
        (700, "thermal-in-cgame.conf"),
        (703, "thermal-in-recharge.conf"),
    ];
    entries.into_iter().map(|(k, v)| (k, v.to_string())).collect()
}

/// Built-in ColorOS-calibrated fallback profile when no `/odm/etc/thermal-*.conf`
/// file is accessible on disk (note: unlike raw HyperOS normal.conf which clamps
/// GPU to state 4 at 15°C and CPU7 to 2.74 GHz at 25°C, our ColorOS fallback keeps
/// full unthrottled clocks below 36°C while preserving Xiaomi's progressive safety curve).
pub fn builtin_onyx_profile(sconfig: i32) -> ThermalProfile {
    let text = match sconfig {
        500 | 501 => BUILTIN_HP_LOWPOWER_CONF,
        50..=61 => BUILTIN_HIGH_PERF_CONF,
        18..=25 => BUILTIN_MGAME_CONF,
        6 => BUILTIN_NOLIMITS_CONF,
        _ => BUILTIN_BALANCED_CONF,
    };
    let mut prof = parse_thermal_profile(text, "builtin-onyx", sconfig);
    ensure_base_sensors(&mut prof);
    prof
}

/// Ensures `[BAT_SOC]`, `[TEMP_AWARE]`, `[VIRTUAL-SENSOR0]`, and `[MONITOR-SENSOR0]`
/// are present on every loaded profile (matching `mi_thermald`'s persistent `tsi_head`).
pub fn ensure_base_sensors(profile: &mut ThermalProfile) {
    let (sim, virt, dyn_mon) = onyx_base_sensors();
    for s in sim {
        if !profile.simulated_sensors.iter().any(|x| x.name == s.name) {
            profile.simulated_sensors.push(s);
        }
    }
    for v in virt {
        if !profile.virtual_sensors.iter().any(|x| x.name == v.name) {
            profile.virtual_sensors.push(v);
        }
    }
    if !profile
        .monitor_rules
        .iter()
        .any(|m| m.devices.len() == 1 && m.devices[0] == "VIRTUAL-SENSOR0")
    {
        profile.monitor_rules.insert(0, dyn_mon);
    }
}

const BUILTIN_BALANCED_CONF: &str = r#"
[ONYX-SS-CPU0]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu0
polling	2000
trig	37000	39000	41000	45000	48000
clr	35000	37000	39000	43000	46000
target	1900800	1785600	1516800	1401600	1075200

[ONYX-SS-CPU2]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu2
polling	2000
trig	36000	38000	40000	42000	44000	46000	48000
clr	34000	36000	38000	40000	42000	44000	46000
target	2707200	2438400	2073600	1824000	1516800	1286400	940800

[ONYX-SS-CPU5]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu5
polling	2000
trig	36000	38000	40000	42000	44000	46000	48000
clr	34000	36000	38000	40000	42000	44000	46000
target	2611200	2323200	2073600	1824000	1516800	1286400	940800

[ONYX-SS-CPU7]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu7
polling	2000
trig	36000	38000	40000	42000	44000	46000	48000
clr	34000	36000	38000	40000	42000	44000	46000
target	2841600	2515200	2169600	1920000	1478400	1228800	960000

[ONYX-PID-CPU7-TJ]
algo_type	pid
sensor	cpu-2-0-0
device	cpu7
polling	1000
set_point	95000
set_point_clr	88000
p_const	12.0
i_const	1.5
d_const	2.0
err_weight	1.0
i_samples	5
dev_units_per_calc	115200
freq_scale	1.0

[ONYX-MONITOR-GPU]
algo_type	monitor
sensor	VIRTUAL-SENSOR0
device	gpu
polling	2000
trig	38000	41000	44000	47000
clr	36000	39000	42000	45000
target	2	4	6	8

[ONYX-SIC-BAT]
algo_type	sic
sensor	VIRTUAL-SENSOR0
device	thermal_fcc_override
polling	2000
proportion	0
trig	15000	34600	38500	41300	44500	46000
clr	14000	33000	37700	39500	44000	45500
target	0	36500	39000	41500	44500	46000
ks	0	2000000	8000000	3500000	3500000	3500000
ki	0	50000	100000	50000	25000	25000
kc	0	10000	400000	50000	250000	250000
max	15600	12500	8000	5000	2000	600
min	15600	5000	5000	2500	1000	600

[ONYX-MONITOR-BCL]
algo_type	monitor
sensor	BAT_SOC
device	cpu2+cpu5+cpu7
polling	2000
trig	5
clr	6
target	1190400+1190400+1094400
reverse	1
"#;

const BUILTIN_HIGH_PERF_CONF: &str = r#"
[ONYX-PER-SS-CPU2]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu2
polling	2000
trig	40000	43000	45000	47000	49000
clr	38000	41000	43000	45000	47000
target	2707200	2323200	1920000	1516800	1056000

[ONYX-PER-SS-CPU5]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu5
polling	2000
trig	40000	43000	45000	47000	49000
clr	38000	41000	43000	45000	47000
target	2611200	2208000	1824000	1401600	940800

[ONYX-PER-SS-CPU7]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu7
polling	2000
trig	40000	43000	45000	47000	49000
clr	38000	41000	43000	45000	47000
target	2956800	2515200	2054400	1478400	960000

[ONYX-PER-MONITOR-GPU]
algo_type	monitor
sensor	VIRTUAL-SENSOR0
device	gpu
polling	2000
trig	42000	45000	48000
clr	40000	43000	46000
target	2	5	8

[ONYX-PER-SIC-BAT]
algo_type	sic
sensor	VIRTUAL-SENSOR0
device	thermal_fcc_override
polling	2000
proportion	25
trig	15000	35500	39500	43000	46000
clr	14000	34000	38000	41500	45000
target	0	37300	40500	43500	46000
ks	0	3000000	3000000	3500000	3500000
ki	0	100000	100000	25000	25000
kc	0	400000	400000	250000	250000
max	15600	13500	8000	4000	1000
min	15600	6000	4000	2000	600
"#;

const BUILTIN_HP_LOWPOWER_CONF: &str = r#"
[ONYX-LP-SS-CPU0]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu0
polling	2000
trig	33000	38000	43000	46000
clr	31000	36000	41000	44000
target	1632000	1401600	1190400	748800

[ONYX-LP-SS-CPU2]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu2
polling	2000
trig	25000	36000	40000	43000	45000
clr	23000	34000	38000	41000	43500
target	2323200	2073600	1824000	1516800	940800

[ONYX-LP-SS-CPU5]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu5
polling	2000
trig	25000	36000	40000	43000	45000
clr	23000	34000	38000	41000	43500
target	2208000	1920000	1728000	1401600	940800

[ONYX-LP-SS-CPU7]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu7
polling	2000
trig	25000	37000	40000	43000	45000
clr	23000	35000	38000	41000	43500
target	2169600	1920000	1670400	1228800	787200

[ONYX-LP-MONITOR-GPU]
algo_type	monitor
sensor	VIRTUAL-SENSOR0
device	gpu
polling	2000
trig	25000	38000	42000	45000
clr	23000	36000	40000	43000
target	3	5	7	9
"#;

const BUILTIN_MGAME_CONF: &str = r#"
[ONYX-MGAME-SS-CPU2]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu2
polling	2000
trig	40000	42500	43900	45300	46500
clr	38500	41500	43000	44400	45500
target	2515200	2208000	1920000	1516800	1056000

[ONYX-MGAME-SS-CPU5]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu5
polling	2000
trig	40000	42500	43900	45300	46500
clr	38500	41500	43000	44400	45500
target	2438400	2208000	1920000	1516800	1056000

[ONYX-MGAME-SS-CPU7]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu7
polling	2000
trig	40000	42500	43900	45300	46500
clr	38500	41500	43000	44400	45500
target	2630400	2284800	1920000	1670400	1094400

[ONYX-MGAME-MONITOR-GPU]
algo_type	monitor
sensor	VIRTUAL-SENSOR0
device	gpu
polling	2000
trig	42000	45000	47500
clr	40000	43500	46000
target	2	4	7
"#;

const BUILTIN_NOLIMITS_CONF: &str = r#"
[ONYX-NOLIMITS-SS-CPU2]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu2
polling	2000
trig	51000
clr	49500
target	940800

[ONYX-NOLIMITS-SS-CPU5]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu5
polling	2000
trig	51000
clr	49500
target	940800

[ONYX-NOLIMITS-SS-CPU7]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu7
polling	2000
trig	51000
clr	49500
target	960000

[ONYX-NOLIMITS-MONITOR-DYNAMIC-TTJ]
algo_type	monitor
sensor	VIRTUAL-SENSOR0
device	dynamic_ttj
polling	2000
trig	10000
clr	8000
target	1105118
"#;
