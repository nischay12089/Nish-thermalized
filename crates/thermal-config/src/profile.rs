//! `thermal-*.conf` profile parser (mi_thermald `config.c` `load_config` +
//! `filter_invalid_tci`). Values are taken verbatim; a rule is dropped only where
//! mi_thermald drops it (no/short trig-clr-target tables, device-count mismatch, `disable`).

use std::collections::HashMap;
use thermal_types::{
    MonitorRule, SicRule, SimulatedSensorDef, StepWiseRule, ThermalProfile, VirtualSensorDef,
};

/// mi_thermald `polling` default (`config.c`, case 4).
const DEFAULT_POLLING_MS: u32 = 1000;

type Section = HashMap<String, Vec<String>>;

fn first<'a>(kv: &'a Section, key: &str) -> Option<&'a str> {
    kv.get(key).and_then(|v| v.first()).map(String::as_str)
}

fn ints<T: std::str::FromStr>(kv: &Section, key: &str) -> Vec<T> {
    kv.get(key)
        .map(|v| v.iter().filter_map(|t| t.parse().ok()).collect())
        .unwrap_or_default()
}

fn devices(kv: &Section) -> Vec<String> {
    first(kv, "device")
        .map(|d| d.split('+').filter(|s| !s.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

/// `target a+b+c  d+e+f ...` -> `[tier][device]`; every row must have exactly `device_cnt` values.
fn target_matrix<T: std::str::FromStr>(kv: &Section, device_cnt: usize) -> Option<Vec<Vec<T>>> {
    let rows: Vec<Vec<T>> = kv
        .get("target")?
        .iter()
        .map(|tok| tok.split('+').filter_map(|p| p.parse().ok()).collect())
        .collect();
    rows.iter().all(|r| r.len() == device_cnt).then_some(rows)
}

fn flush(name: &str, kv: &Section, out: &mut ThermalProfile) {
    if name.is_empty() || kv.is_empty() || kv.contains_key("disable") {
        return;
    }
    let polling_ms = first(kv, "polling").and_then(|s| s.parse().ok()).unwrap_or(DEFAULT_POLLING_MS);
    let name = name.to_string();
    match first(kv, "algo_type").map(str::to_ascii_lowercase).as_deref() {
        Some("simulated") => {
            if let Some(path) = first(kv, "path") {
                out.simulated_sensors.push(SimulatedSensorDef { name, path: path.into(), polling_ms });
            }
        }
        Some("virtual") => {
            let sensors: Vec<String> = kv.get("sensors").cloned().unwrap_or_default();
            let weights: Vec<i64> = ints(kv, "weight");
            if sensors.is_empty() || sensors.len() != weights.len() {
                return;
            }
            out.virtual_sensors.push(VirtualSensorDef {
                name,
                sensors,
                weights,
                weight_sum: first(kv, "weight_sum").and_then(|s| s.parse().ok()).unwrap_or(1000),
                compensation_mc: first(kv, "compensation").and_then(|s| s.parse().ok()).unwrap_or(0),
                polling_ms,
            });
        }
        Some(algo @ ("monitor" | "ss" | "sic")) => {
            let (Some(sensor), devs) = (first(kv, "sensor").map(str::to_string), devices(kv)) else { return };
            let trig: Vec<i32> = ints(kv, "trig");
            let clr: Vec<i32> = ints(kv, "clr");
            let reverse = first(kv, "reverse").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0) != 0;
            let n = trig.len();
            if devs.is_empty() || n == 0 || clr.len() != n {
                return;
            }
            if algo == "sic" {
                let (Some(target_temps), ks, ki, kc, max_ma, min_ma) = (
                    target_matrix::<i32>(kv, devs.len()),
                    ints::<i64>(kv, "ks"),
                    ints::<i64>(kv, "ki"),
                    ints::<i64>(kv, "kc"),
                    ints::<i32>(kv, "max"),
                    ints::<i32>(kv, "min"),
                ) else { return };
                if [target_temps.len(), ks.len(), ki.len(), kc.len(), max_ma.len(), min_ma.len()]
                    .iter()
                    .any(|&l| l != n)
                {
                    return;
                }
                out.sic_rules.push(SicRule {
                    name, sensor, devices: devs, polling_ms,
                    proportion: first(kv, "proportion").and_then(|s| s.parse().ok()).unwrap_or(0),
                    trig, clr, target_temps, ks, ki, kc, max_ma, min_ma, reverse,
                });
                return;
            }
            let Some(targets) = target_matrix::<i64>(kv, devs.len()).filter(|t| t.len() == n) else { return };
            if algo == "ss" {
                out.ss_rules.push(StepWiseRule { name, sensor, devices: devs, polling_ms, trig, clr, targets, reverse });
            } else {
                out.monitor_rules.push(MonitorRule { name, sensor, devices: devs, polling_ms, trig, clr, targets, reverse });
            }
        }
        _ => {}
    }
}

/// Parses decrypted `thermal-*.conf` text into a [`ThermalProfile`].
pub fn parse_thermal_profile(text: &str, source_name: &str, sconfig: i32) -> ThermalProfile {
    let mut profile = ThermalProfile { source_name: source_name.into(), sconfig, ..Default::default() };
    let (mut cur, mut kv) = (String::new(), Section::new());
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.len() > 2 && line.starts_with('[') && line.ends_with(']') {
            flush(&cur, &kv, &mut profile);
            cur = line[1..line.len() - 1].trim().to_string();
            kv.clear();
        } else if let Some(key) = line.split_whitespace().next() {
            kv.insert(key.to_ascii_lowercase(), line.split_whitespace().skip(1).map(str::to_string).collect());
        }
    }
    flush(&cur, &kv, &mut profile);
    profile
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[INDIA-SS-CPU7]\nalgo_type\tss\nsensor\tVIRTUAL-SENSOR0\ndevice\tcpu7\npolling\t2000\n\
trig\t25000\t30000\nclr\t23000\t28000\ntarget\t2745600\t2515200\n\
[INDIA-MONITOR-BCL]\nalgo_type\tmonitor\nsensor\tBAT_SOC\ndevice\tcpu2+cpu5\npolling\t2000\n\
trig\t5\nclr\t6\ntarget\t1190400+1094400\nreverse\t1\n\
[BAD]\nalgo_type\tss\nsensor\tX\ndevice\tcpu0+cpu1\ntrig\t1\nclr\t1\ntarget\t5\n";

    #[test]
    fn parses_verbatim_and_drops_device_count_mismatch() {
        let p = parse_thermal_profile(SAMPLE, "t.conf", 0);
        assert_eq!(p.ss_rules.len(), 1);
        assert_eq!(p.ss_rules[0].trig, vec![25000, 30000]);
        assert_eq!(p.ss_rules[0].targets, vec![vec![2745600], vec![2515200]]);
        assert_eq!(p.monitor_rules.len(), 1);
        assert!(p.monitor_rules[0].reverse);
        assert_eq!(p.monitor_rules[0].targets[0], vec![1190400, 1094400]);
    }
}
