//! `thermald-devices.conf` parser (`[ name: cooling_name: path: def_target: select_higher: ]`).

use std::collections::HashMap;
use thermal_types::CoolingDeviceSpec;

pub fn parse_devices_conf(text: &str) -> Vec<CoolingDeviceSpec> {
    let mut out = Vec::new();
    let mut block: Option<HashMap<String, String>> = None;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        match (line, block.as_mut()) {
            ("[", _) => block = Some(HashMap::new()),
            ("]", _) => {
                if let Some(f) = block.take() {
                    if let Some(name) = f.get("name") {
                        out.push(CoolingDeviceSpec {
                            name: name.clone(),
                            cooling_name: f.get("cooling_name").cloned(),
                            sysfs_path: f.get("path").cloned(),
                            def_target: f.get("def_target").and_then(|v| v.parse().ok()).unwrap_or(0),
                            select_higher: f.get("select_higher").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0) != 0, // C default
                        });
                    }
                }
            }
            (l, Some(f)) => {
                if let Some((k, v)) = l.split_once(':') {
                    f.insert(k.trim().to_lowercase(), v.trim().to_string());
                }
            }
            _ => {}
        }
    }
    out
}
