//! Parsers for:
//! - Xiaomi `thermal-map*.conf` (`[0:thermal-in-normal.conf]`, `[19:thermal-in-mgame.conf]`, ...)
//! - Xiaomi `/vendor/etc/thermald-devices.conf` (`[ name:... cooling_name:... path:... def_target:... select_higher:... ]`)
//! - Xiaomi `thermal-*.conf` (`simulated`, `Virtual`, `monitor`, `ss`, `sic`, `chrono`, `pid`)
//! - Xiaomi `/odm/etc/thermalbreakboostconfig.xml` (`<PerfBreak><Config Hint="..." Scence="..."><Child .../>`)
//! - Qualcomm/Oplus `/vendor/etc/thermal-engine.conf` (`monitor`, `pid`, `ss`, `virtual`)

use std::collections::HashMap;
use thermal_types::{
    ChronoRule, CoolingDeviceSpec, MonitorRule, PerfBreakConfig, PerfBreakTier, PidRule, SicRule,
    SimulatedSensorDef, StepWiseRule, ThermalProfile, VirtualSensorDef,
};

/// Parses Xiaomi `thermal-map*.conf` lines of the form `[27:thermal-in-charge.conf]`.
pub fn parse_thermal_map(text: &str) -> HashMap<i32, String> {
    let mut map = HashMap::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let inner = line.trim_start_matches('[').trim_end_matches(']').trim();
        if let Some((id_str, fname)) = inner.split_once(':') {
            if let Ok(id) = id_str.trim().parse::<i32>() {
                let clean = fname.trim().to_string();
                if !clean.is_empty() {
                    map.insert(id, clean);
                }
            }
        }
    }
    map
}

/// Parses `/vendor/etc/thermald-devices.conf` bracket blocks.
pub fn parse_devices_conf(text: &str) -> Vec<CoolingDeviceSpec> {
    let mut out = Vec::new();
    let mut in_block = false;
    let mut fields: HashMap<String, String> = HashMap::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[" {
            in_block = true;
            fields.clear();
            continue;
        }
        if line == "]" {
            if in_block {
                if let Some(name) = fields.get("name").cloned() {
                    let cooling_name = fields.get("cooling_name").cloned();
                    let sysfs_path = fields.get("path").cloned();
                    let def_target = fields
                        .get("def_target")
                        .and_then(|v| v.parse::<i64>().ok())
                        .unwrap_or(0);
                    let select_higher = fields
                        .get("select_higher")
                        .and_then(|v| v.parse::<i32>().ok())
                        .unwrap_or(1)
                        != 0;
                    out.push(CoolingDeviceSpec {
                        name,
                        cooling_name,
                        sysfs_path,
                        def_target,
                        select_higher,
                    });
                }
            }
            in_block = false;
            fields.clear();
            continue;
        }
        if in_block {
            if let Some((k, v)) = line.split_once(':') {
                fields.insert(k.trim().to_lowercase(), v.trim().to_string());
            }
        }
    }
    out
}

fn parse_i32_list(tokens: &[&str]) -> Vec<i32> {
    tokens
        .iter()
        .filter_map(|t| t.trim().parse::<i32>().ok())
        .collect()
}

fn parse_i64_list(tokens: &[&str]) -> Vec<i64> {
    tokens
        .iter()
        .filter_map(|t| t.trim().parse::<i64>().ok())
        .collect()
}

fn parse_u32_list(tokens: &[&str]) -> Vec<u32> {
    tokens
        .iter()
        .filter_map(|t| t.trim().parse::<u32>().ok())
        .collect()
}

/// Parses `+`-joined target matrices like `1190400+1190400+1094400` across tiers.
fn parse_target_matrix_i64(tokens: &[&str], device_cnt: usize) -> Vec<Vec<i64>> {
    let mut rows = Vec::with_capacity(tokens.len());
    for tok in tokens {
        let mut vals: Vec<i64> = tok
            .split('+')
            .filter_map(|p| p.trim().parse::<i64>().ok())
            .collect();
        if vals.is_empty() {
            continue;
        }
        while vals.len() < device_cnt {
            let last = *vals.last().unwrap_or(&0);
            vals.push(last);
        }
        vals.truncate(device_cnt.max(1));
        rows.push(vals);
    }
    rows
}

fn parse_target_matrix_i32(tokens: &[&str], device_cnt: usize) -> Vec<Vec<i32>> {
    let mut rows = Vec::with_capacity(tokens.len());
    for tok in tokens {
        let mut vals: Vec<i32> = tok
            .split('+')
            .filter_map(|p| p.trim().parse::<i32>().ok())
            .collect();
        if vals.is_empty() {
            continue;
        }
        while vals.len() < device_cnt {
            let last = *vals.last().unwrap_or(&0);
            vals.push(last);
        }
        vals.truncate(device_cnt.max(1));
        rows.push(vals);
    }
    rows
}

fn flush_section(
    sec_name: &str,
    kv: &HashMap<String, Vec<String>>,
    profile: &mut ThermalProfile,
) {
    if sec_name.is_empty() || kv.is_empty() {
        return;
    }
    if kv
        .get("disable")
        .map(|v| v.first().map(|s| s != "0").unwrap_or(true))
        .unwrap_or(false)
    {
        return;
    }

    let algo = kv
        .get("algo_type")
        .and_then(|v| v.first())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let polling_ms = kv
        .get("polling")
        .or_else(|| kv.get("sampling"))
        .and_then(|v| v.first())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(2000)
        .max(100);

    let toks = |key: &str| -> Vec<&str> {
        kv.get(key)
            .map(|v| v.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default()
    };

    match algo.as_str() {
        "simulated" => {
            if let Some(path) = kv.get("path").and_then(|v| v.first()).cloned() {
                profile.simulated_sensors.push(SimulatedSensorDef {
                    name: sec_name.to_string(),
                    path,
                    polling_ms,
                });
            }
        }
        "virtual" => {
            let sensors: Vec<String> = toks("sensors").into_iter().map(|s| s.to_string()).collect();
            let weights = {
                let w = parse_i64_list(&toks("weight"));
                if w.is_empty() {
                    parse_i64_list(&toks("weights"))
                } else {
                    w
                }
            };
            let weight_sum = kv
                .get("weight_sum")
                .or_else(|| kv.get("weight_denominator"))
                .and_then(|v| v.first())
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or_else(|| {
                    let s: i64 = weights.iter().sum();
                    if s != 0 { s } else { 1000 }
                });
            let compensation_mc = kv
                .get("compensation")
                .or_else(|| kv.get("y_intercept"))
                .and_then(|v| v.first())
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);

            if !sensors.is_empty() && sensors.len() == weights.len() {
                profile.virtual_sensors.push(VirtualSensorDef {
                    name: sec_name.to_string(),
                    sensors,
                    weights,
                    weight_sum: if weight_sum == 0 { 1000 } else { weight_sum },
                    compensation_mc,
                    polling_ms,
                });
            }
        }
        "monitor" => {
            let sensor = kv
                .get("sensor")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            if sensor.is_empty() {
                return;
            }
            // Support both Xiaomi (`device`/`trig`/`clr`/`target`) and QTI (`actions`/`thresholds`/`thresholds_clr`/`action_info`)
            let trig = {
                let t = parse_i32_list(&toks("trig"));
                if t.is_empty() {
                    parse_i32_list(&toks("thresholds"))
                } else {
                    t
                }
            };
            let clr = {
                let c = parse_i32_list(&toks("clr"));
                if c.is_empty() {
                    parse_i32_list(&toks("thresholds_clr"))
                } else {
                    c
                }
            };
            let reverse = kv
                .get("reverse")
                .or_else(|| kv.get("descending"))
                .map(|v| v.first().map(|s| s != "0").unwrap_or(true))
                .unwrap_or(false);

            if let Some(dev_raw) = kv.get("device").and_then(|v| v.first()) {
                let devices: Vec<String> = dev_raw
                    .split('+')
                    .map(|d| d.trim().to_string())
                    .filter(|d| !d.is_empty())
                    .collect();
                let targets = parse_target_matrix_i64(&toks("target"), devices.len());
                let tier_cnt = trig.len().min(clr.len()).min(targets.len());
                if !devices.is_empty() && tier_cnt > 0 {
                    profile.monitor_rules.push(MonitorRule {
                        name: sec_name.to_string(),
                        sensor,
                        devices,
                        polling_ms,
                        trig: trig[..tier_cnt].to_vec(),
                        clr: clr[..tier_cnt].to_vec(),
                        targets: targets[..tier_cnt].to_vec(),
                        reverse,
                    });
                }
            } else if !toks("actions").is_empty() {
                // QTI monitor rule: per-tier actions/action_info -> decompose into 1-tier monitor rules per action
                let act_toks = toks("actions");
                let info_toks = toks("action_info");
                let tier_cnt = trig.len().min(clr.len()).min(act_toks.len()).min(info_toks.len());
                for t in 0..tier_cnt {
                    let devs: Vec<String> = act_toks[t]
                        .split('+')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let vals = parse_target_matrix_i64(&[info_toks[t]], devs.len());
                    if !devs.is_empty() && !vals.is_empty() {
                        profile.monitor_rules.push(MonitorRule {
                            name: format!("{sec_name}_T{t}"),
                            sensor: sensor.clone(),
                            devices: devs,
                            polling_ms,
                            trig: vec![trig[t]],
                            clr: vec![clr[t]],
                            targets: vals,
                            reverse,
                        });
                    }
                }
            }
        }
        "ss" => {
            let sensor = kv
                .get("sensor")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            let dev_raw = kv
                .get("device")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            if sensor.is_empty() || dev_raw.is_empty() {
                return;
            }
            let devices: Vec<String> = dev_raw
                .split('+')
                .map(|d| d.trim().to_string())
                .filter(|d| !d.is_empty())
                .collect();
            let reverse = kv
                .get("reverse")
                .map(|v| v.first().map(|s| s != "0").unwrap_or(true))
                .unwrap_or(false);

            let trig = parse_i32_list(&toks("trig"));
            let clr = parse_i32_list(&toks("clr"));
            let targets = parse_target_matrix_i64(&toks("target"), devices.len());
            let tier_cnt = trig.len().min(clr.len()).min(targets.len());

            let qti_sp = match (
                kv.get("set_point").and_then(|v| v.first()).and_then(|s| s.parse::<i32>().ok()),
                kv.get("set_point_clr").and_then(|v| v.first()).and_then(|s| s.parse::<i32>().ok()),
            ) {
                (Some(sp), Some(sp_clr)) => {
                    let lim = kv
                        .get("device_max_limit")
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<i32>().ok())
                        .unwrap_or(0);
                    Some((sp, sp_clr, lim))
                }
                _ => None,
            };

            if tier_cnt > 0 || qti_sp.is_some() {
                profile.ss_rules.push(StepWiseRule {
                    name: sec_name.to_string(),
                    sensor,
                    devices,
                    polling_ms,
                    trig: trig[..tier_cnt].to_vec(),
                    clr: clr[..tier_cnt].to_vec(),
                    targets: targets[..tier_cnt].to_vec(),
                    reverse,
                    qti_set_point: qti_sp,
                });
            }
        }
        "pid" => {
            let sensor = kv
                .get("sensor")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            let device = kv
                .get("device")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            let sp = kv
                .get("set_point")
                .and_then(|v| v.first())
                .and_then(|s| s.parse::<i32>().ok());
            let sp_clr = kv
                .get("set_point_clr")
                .and_then(|v| v.first())
                .and_then(|s| s.parse::<i32>().ok());
            if let (false, false, Some(set_point_mc), Some(set_point_clr_mc)) =
                (sensor.is_empty(), device.is_empty(), sp, sp_clr)
            {
                let get_f32 = |k: &str, def: f32| {
                    kv.get(k)
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<f32>().ok())
                        .unwrap_or(def)
                };
                profile.pid_rules.push(PidRule {
                    name: sec_name.to_string(),
                    sensor,
                    device,
                    polling_ms,
                    set_point_mc,
                    set_point_clr_mc,
                    p_const: get_f32("p_const", 1.0),
                    i_const: get_f32("i_const", 0.1),
                    d_const: get_f32("d_const", 0.0),
                    err_weight: get_f32("err_weight", 1.0),
                    i_samples: kv
                        .get("i_samples")
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(5)
                        .max(1),
                    dev_units_per_calc: kv
                        .get("dev_units_per_calc")
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<i64>().ok())
                        .unwrap_or(100_000),
                    freq_scale: get_f32("freq_scale", 1.0),
                    max_limit: kv
                        .get("device_max_limit")
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<i64>().ok()),
                });
            }
        }
        "sic" => {
            let sensor = kv
                .get("sensor")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            let dev_raw = kv
                .get("device")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            if sensor.is_empty() || dev_raw.is_empty() {
                return;
            }
            let devices: Vec<String> = dev_raw
                .split('+')
                .map(|d| d.trim().to_string())
                .filter(|d| !d.is_empty())
                .collect();
            let proportion = kv
                .get("proportion")
                .and_then(|v| v.first())
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            let trig = parse_i32_list(&toks("trig"));
            let clr = parse_i32_list(&toks("clr"));
            let target_temps = parse_target_matrix_i32(&toks("target"), devices.len());
            let ks = parse_i64_list(&toks("ks"));
            let ki = parse_i64_list(&toks("ki"));
            let kc = parse_i64_list(&toks("kc"));
            let max_ma = parse_i32_list(&toks("max"));
            let min_ma = parse_i32_list(&toks("min"));
            let reverse = kv
                .get("reverse")
                .map(|v| v.first().map(|s| s != "0").unwrap_or(true))
                .unwrap_or(false);

            let tier_cnt = trig
                .len()
                .min(clr.len())
                .min(target_temps.len())
                .min(ks.len())
                .min(ki.len())
                .min(kc.len())
                .min(max_ma.len())
                .min(min_ma.len());

            if !devices.is_empty() && tier_cnt > 0 {
                profile.sic_rules.push(SicRule {
                    name: sec_name.to_string(),
                    sensor,
                    devices,
                    polling_ms,
                    proportion,
                    trig: trig[..tier_cnt].to_vec(),
                    clr: clr[..tier_cnt].to_vec(),
                    target_temps: target_temps[..tier_cnt].to_vec(),
                    ks: ks[..tier_cnt].to_vec(),
                    ki: ki[..tier_cnt].to_vec(),
                    kc: kc[..tier_cnt].to_vec(),
                    max_ma: max_ma[..tier_cnt].to_vec(),
                    min_ma: min_ma[..tier_cnt].to_vec(),
                    reverse,
                });
            }
        }
        "chrono" => {
            let sensor = kv
                .get("sensor")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            let dev_raw = kv
                .get("device")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            if sensor.is_empty() || dev_raw.is_empty() {
                return;
            }
            let devices: Vec<String> = dev_raw
                .split('+')
                .map(|d| d.trim().to_string())
                .filter(|d| !d.is_empty())
                .collect();
            let trig = parse_i32_list(&toks("trig"));
            let clr = parse_i32_list(&toks("clr"));
            let delay_mins = parse_u32_list(&toks("delay"));
            let targets = parse_target_matrix_i64(&toks("target"), devices.len());
            let reverse = kv
                .get("reverse")
                .map(|v| v.first().map(|s| s != "0").unwrap_or(true))
                .unwrap_or(false);

            let tier_cnt = trig
                .len()
                .min(clr.len())
                .min(delay_mins.len())
                .min(targets.len());
            if !devices.is_empty() && tier_cnt > 0 {
                profile.chrono_rules.push(ChronoRule {
                    name: sec_name.to_string(),
                    sensor,
                    devices,
                    polling_ms,
                    trig: trig[..tier_cnt].to_vec(),
                    clr: clr[..tier_cnt].to_vec(),
                    delay_mins: delay_mins[..tier_cnt].to_vec(),
                    targets: targets[..tier_cnt].to_vec(),
                    reverse,
                });
            }
        }
        _ => {}
    }
}

/// Parses a Xiaomi (`thermal-*.conf`) or QTI (`thermal-engine.conf`) profile text.
pub fn parse_thermal_profile(text: &str, source_name: &str, sconfig: i32) -> ThermalProfile {
    let mut profile = ThermalProfile {
        source_name: source_name.to_string(),
        sconfig,
        ..Default::default()
    };

    let mut cur_section = String::new();
    let mut cur_kv: HashMap<String, Vec<String>> = HashMap::new();

    for raw_line in text.lines() {
        let no_comment = match raw_line.split_once('#') {
            Some((before, _)) => before,
            None => raw_line,
        };
        let line = no_comment.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && line.len() > 2 {
            flush_section(&cur_section, &cur_kv, &mut profile);
            cur_section = line[1..line.len() - 1].trim().to_string();
            cur_kv.clear();
            continue;
        }
        if cur_section.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        if let Some(key) = parts.next() {
            let vals: Vec<String> = parts.map(|s| s.to_string()).collect();
            cur_kv.insert(key.to_ascii_lowercase(), vals);
        }
    }
    flush_section(&cur_section, &cur_kv, &mut profile);
    profile
}

fn extract_xml_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let pat = format!("{attr}=\"");
    let start = tag.find(&pat)? + pat.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

/// Parses `/odm/etc/thermalbreakboostconfig.xml` `<PerfBreak>` configurations.
pub fn parse_perf_break_xml(xml: &str) -> Vec<PerfBreakConfig> {
    let mut configs = Vec::new();
    let mut cur_cfg: Option<PerfBreakConfig> = None;

    let mut idx = 0;
    while let Some(open) = xml[idx..].find('<') {
        let tag_start = idx + open;
        let Some(close) = xml[tag_start..].find('>') else {
            break;
        };
        let tag = xml[tag_start + 1..tag_start + close].trim();
        idx = tag_start + close + 1;

        if tag.starts_with("!--") {
            continue;
        }
        if tag.starts_with("Config ") {
            let hint = extract_xml_attr(tag, "Hint")
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            let scene = extract_xml_attr(tag, "Scence")
                .or_else(|| extract_xml_attr(tag, "Scene"))
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            cur_cfg = Some(PerfBreakConfig {
                hint,
                scene,
                tiers: Vec::new(),
            });
        } else if tag.starts_with("/Config") {
            if let Some(mut c) = cur_cfg.take() {
                c.tiers.sort_by_key(|t| t.trig_temp_mc);
                configs.push(c);
            }
        } else if tag.starts_with("Child ") {
            if let Some(ref mut c) = cur_cfg {
                if let Some(trig) = extract_xml_attr(tag, "Trig").and_then(|s| s.parse::<i32>().ok())
                {
                    let t0 = extract_xml_attr(tag, "Target0").unwrap_or("").trim().to_string();
                    let t1 = extract_xml_attr(tag, "Target1").unwrap_or(&t0).trim().to_string();
                    let t2 = extract_xml_attr(tag, "Target2").unwrap_or(&t1).trim().to_string();
                    c.tiers.push(PerfBreakTier {
                        trig_temp_mc: trig,
                        targets: [t0, t1, t2],
                    });
                }
            }
        }
    }
    configs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_onyx_normal_profile_accurately() {
        let sample = r#"
[BAT_SOC]
algo_type	simulated
path	/sys/class/power_supply/battery/capacity
polling	10000

[VIRTUAL-SENSOR0]
algo_type	Virtual
sensors	battery	pa_therm0	pa_therm1	quiet_therm	charger_therm	wifi_therm	cpu_therm
weight	242	424	-165	715	-228	222	-268
polling	1000
weight_sum	1000
compensation	1034

[INDIA-SS-CPU7]
algo_type	ss
sensor	VIRTUAL-SENSOR0
device	cpu7
polling	2000
trig	25000	30000	36000
clr	23000	28000	34000
target	2745600	2515200	2169600

[INDIA-SIC-BAT]
algo_type	sic
sensor	VIRTUAL-SENSOR0
device	thermal_fcc_override
polling	2000
proportion	0
trig	15000	34600	38500
clr	14000	33000	37700
target	0	36500	39000
ks	0	2000000	8000000
ki	0	50000	100000
kc	0	10000	400000
max	15600	10000	8000
min	15600	5000	5000

[INDIA-MONITOR-BCL]
algo_type	monitor
sensor	BAT_SOC
device	cpu2+cpu5+cpu7
polling	2000
trig	5
clr	6
target	1190400+1190400+1094400
reverse	1
"#;
        let prof = parse_thermal_profile(sample, "thermal-in-normal.conf", 0);
        assert_eq!(prof.simulated_sensors.len(), 1);
        assert_eq!(prof.virtual_sensors.len(), 1);
        assert_eq!(prof.virtual_sensors[0].compensation_mc, 1034);
        assert_eq!(prof.ss_rules.len(), 1);
        assert_eq!(prof.ss_rules[0].targets[0][0], 2_745_600);
        assert_eq!(prof.sic_rules.len(), 1);
        assert_eq!(prof.sic_rules[0].ks[2], 8_000_000);
        assert_eq!(prof.monitor_rules.len(), 1);
        assert!(prof.monitor_rules[0].reverse);
        assert_eq!(prof.monitor_rules[0].devices, vec!["cpu2", "cpu5", "cpu7"]);
        assert_eq!(
            prof.monitor_rules[0].targets[0],
            vec![1_190_400, 1_190_400, 1_094_400]
        );
    }

    #[test]
    fn parses_perf_break_xml() {
        let xml = r#"
<BoostConfigs>
    <PerfBreak>
        <Config Hint="4224" Scence="0">
            <Child Trig="35000"
                Target0="boost:1 cpu0:1900800 cpu2:2803200 cpu5:2702200 cpu7:2841600"
                Target1="boost:1 cpu0:1900800 cpu2:2803200 cpu5:2702200 cpu7:2841600"
                Target2="boost:1 cpu0:1785600 cpu2:2611200 cpu5:2611200 cpu7:2745600"/>
        </Config>
    </PerfBreak>
</BoostConfigs>"#;
        let cfgs = parse_perf_break_xml(xml);
        assert_eq!(cfgs.len(), 1);
        assert_eq!(cfgs[0].hint, 4224);
        assert_eq!(cfgs[0].tiers[0].trig_temp_mc, 35000);
    }
}
