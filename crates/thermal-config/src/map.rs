//! Region selection and `[sconfig:file]` map parsing, ported from mi_thermald.
//!
//! mi_thermald ships three maps, picked by `ro.boot.hwversion` through `thermal-region-map.conf`
//! (`main.c`): `thermal-map.conf` (default / CN, files `thermal-*.conf`), `thermal-map-global.conf`
//! (`thermal-gl-*`) and `thermal-map-india.conf` (`thermal-in-*`, plus `iec` / `demo` variants).

use std::collections::HashMap;

pub const DATA_CONFIG_DIR: &str = "/data/vendor/thermal/config";
pub const DEFAULT_MAP: &str = "thermal-map.conf";
/// Highest accepted sconfig id (`mode >= 0x801` is rejected by `parse_thermal_map`).
const MAX_SCONFIG: i64 = 0x800;

/// `parse_thermal_map`: every `[<id>:<name>.conf]` item, scanned item by item (an item ends at
/// the next `[`). Items with an id above 2048 or a name that does not run `t...conf` are skipped.
/// The first item for an id wins, as in the C lookup loop.
pub fn parse_thermal_map(text: &str) -> HashMap<i32, String> {
    let mut map = HashMap::new();
    for item in text.split('[').skip(1) {
        let Some(start) = item.find(|c: char| c.is_ascii_digit()) else { continue };
        let digits = item[start..].find(|c: char| !c.is_ascii_digit()).unwrap_or(item.len() - start);
        let Ok(id) = item[start..start + digits].parse::<i64>() else { continue };
        if id > MAX_SCONFIG {
            continue;
        }
        let Some(colon) = item[start + digits..].find(':') else { continue };
        let after = &item[start + digits + colon + 1..];
        let Some(t) = after.find('t') else { continue };
        let name = &after[t..];
        let Some(dot) = name.find('.') else { continue };
        if name[..dot].contains(' ') || !name[dot..].starts_with(".conf") {
            continue;
        }
        map.entry(id as i32).or_insert_with(|| name[..dot + 5].to_string());
    }
    map
}

/// Region-map lookup: for each line, `<hwversion prefix>:<map file>`; the line applies when its
/// key is a prefix of `hwversion`, and counts only if the named map exists (`exists`, probed
/// `/vendor/etc` then `/odm/etc` by the caller). A line whose file is missing falls through to
/// the next line, exactly like the C loop.
///
/// Deviation: the C code drops the last character of the file name to strip the newline; the
/// decoded device file has no trailing newline, so the name is trimmed instead.
pub fn region_map_file(text: &str, hwversion: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    text.lines().find_map(|line| {
        let mut toks = line.split(':');
        let key = toks.next()?;
        if !hwversion.starts_with(key) {
            return None;
        }
        toks.map(|t| t.trim_matches(|c: char| c.is_whitespace() || c.is_control()))
            .find(|t| t.starts_with("thermal") && exists(t))
            .map(str::to_string)
    })
}

/// Where the cloud/override map lives for a given base map file name.
pub fn data_map_path(map_file: &str) -> String {
    format!("{DATA_CONFIG_DIR}/{map_file}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION: &str = "7.21.0:thermal-map-india.conf\n7.10.0:thermal-map-global.conf\n7.29.0:thermal-map-india.conf";

    #[test]
    fn region_picks_the_hwversion_prefix_and_requires_the_file() {
        let all = |_: &str| true;
        assert_eq!(region_map_file(REGION, "7.29.0", all).as_deref(), Some("thermal-map-india.conf"));
        assert_eq!(region_map_file(REGION, "7.10.1", |_| true), None); // no key is a prefix of 7.10.1
        assert_eq!(region_map_file(REGION, "7.10.0", all).as_deref(), Some("thermal-map-global.conf"));
        assert_eq!(region_map_file(REGION, "7.10.0", |f| f != "thermal-map-global.conf"), None);
        assert_eq!(region_map_file(REGION, "unknown", all), None);
    }

    #[test]
    fn map_items_follow_the_c_scanner() {
        let m = parse_thermal_map(
            "[0:thermal-in-normal.conf]\n[27:thermal-in-charge.conf]\n[27:thermal-dup.conf]\n\
             [3000:thermal-x.conf]\n[5:other.txt]\n[6 thermal-y.conf]\n[7:thermal-z.conf\n[8:thermal-w.conf]",
        );
        assert_eq!(m[&0], "thermal-in-normal.conf");
        assert_eq!(m[&27], "thermal-in-charge.conf"); // first duplicate wins
        assert!(!m.contains_key(&3000)); // above 2048
        assert!(!m.contains_key(&5)); // not a .conf name
        assert!(!m.contains_key(&6)); // no ':' separator
        assert_eq!(m[&7], "thermal-z.conf"); // missing ']' is fine, the item ends at '[' / end
        assert_eq!(m[&8], "thermal-w.conf");
    }
}
