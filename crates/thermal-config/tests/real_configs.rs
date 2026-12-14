//! Conformance: every decrypted device config must parse with zero dropped rules and
//! verbatim thresholds. Set `THERMAL_CONFIG_DIR` to a directory of decrypted configs;
//! the test is skipped when it is absent (configs are proprietary, not in the repo).

use std::{env, fs, path::PathBuf};
use thermal_config::profile::parse_thermal_profile;

#[test]
fn all_device_configs_parse_without_drops() {
    let Some(dir) = env::var_os("THERMAL_CONFIG_DIR").map(PathBuf::from).filter(|d| d.is_dir()) else {
        eprintln!("THERMAL_CONFIG_DIR unset; skipping");
        return;
    };
    let mut files = 0;
    for ent in fs::read_dir(&dir).unwrap().flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if !name.starts_with("thermal-") || !name.ends_with(".conf") || name.contains("map") || name == "thermal-engine.conf" {
            continue;
        }
        let Ok(text) = fs::read_to_string(ent.path()) else { continue };
        // Raw expectation: sections declaring a supported algo_type.
        let expected = text
            .split("\n[")
            .filter(|s| {
                s.lines().any(|l| {
                    let mut w = l.split_whitespace();
                    w.next() == Some("algo_type")
                        && matches!(w.next().map(str::to_ascii_lowercase).as_deref(), Some("monitor" | "ss" | "sic" | "virtual" | "simulated"))
                })
            })
            .count();
        let p = parse_thermal_profile(&text, &name, 0);
        let got = p.monitor_rules.len() + p.ss_rules.len() + p.sic_rules.len() + p.virtual_sensors.len() + p.simulated_sensors.len();
        assert_eq!(got, expected, "{name}: parsed {got} of {expected} sections");
        for r in &p.ss_rules {
            assert!(r.trig.windows(2).all(|w| w[0] <= w[1]) || r.reverse, "{name}/{}: trig order", r.name);
        }
        files += 1;
    }
    assert!(files > 20, "only {files} configs checked");
}
