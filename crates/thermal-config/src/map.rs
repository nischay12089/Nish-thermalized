//! `thermal-region-map.conf` / `thermal-map*.conf` resolution (mi_thermald `main.c`
//! region-map block + `config.c` `parse_thermal_map`).

use std::collections::HashMap;
use std::path::Path;

/// Parses `[27:thermal-in-charge.conf]` lines into `sconfig -> file name`.
pub fn parse_thermal_map(text: &str) -> HashMap<i32, String> {
    text.lines()
        .filter_map(|l| {
            let (id, file) = l.trim().strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
            Some((id.trim().parse().ok()?, file.trim().to_string()))
        })
        .collect()
}

/// Picks the map file name from `thermal-region-map.conf` (`<hwversion prefix>:<map file>`),
/// matching mi_thermald: the first line whose key is a prefix of `ro.boot.hwversion`.
pub fn region_map_file(region_map_text: &str, hwversion: &str) -> Option<String> {
    region_map_text.lines().find_map(|l| {
        let (key, file) = l.trim().split_once(':')?;
        (!key.is_empty() && hwversion.starts_with(key) && file.starts_with("thermal")).then(|| file.trim().to_string())
    })
}

/// Ordered candidate paths for a map file (`/vendor/etc` then `/odm/etc`, as mi_thermald probes).
pub fn existing_map_path(file: &str) -> Option<String> {
    ["/vendor/etc", "/odm/etc"]
        .iter()
        .map(|d| format!("{d}/{file}"))
        .find(|p| Path::new(p).exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_prefix_match() {
        let t = "7.21.0:thermal-map-india.conf\n7.29.0:thermal-map-india.conf";
        assert_eq!(region_map_file(t, "7.29.0").as_deref(), Some("thermal-map-india.conf"));
        assert_eq!(region_map_file(t, "9.9.9"), None);
    }

    #[test]
    fn map_lines() {
        let m = parse_thermal_map("[0:thermal-in-normal.conf]\n[27:thermal-in-charge.conf]");
        assert_eq!(m[&27], "thermal-in-charge.conf");
    }
}
