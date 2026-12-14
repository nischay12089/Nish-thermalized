//! ColorOS 17 Scenario & Power-Mode -> Xiaomi `sconfig` Controller.
//!
//! Bridges the core gap between ColorOS 17 and Xiaomi POCO F7 (`onyx`) thermal configs:
//! - Detects ColorOS `High Performance Mode` (`high_performance_mode_on`),
//!   `Battery Saver / Low Power` (`low_power`), and `Super Power Save / Endurance`
//!   (`super_powersave_mode_state`, `super_endurance_mode_state`) with zero JVM
//!   overhead by checking `mtime` on `/data/system/users/0/settings_{system,global}.xml`
//!   plus sysfs/properties.
//! - Reads `/proc/oplus_power/top_process` and `/dev/cpuset/top-app/cgroup.procs` to
//!   classify active foreground workloads (Benchmarks, Genshin, StarRail, Heavy Gaming,
//!   Camera, Video/Streaming, Navigation, Voice/Video Call, Fast Charging, Desktop).
//! - Honors explicit `/sys/class/thermal/thermal_message/sconfig` writes from external
//!   daemons/scripts while keeping `/sys/class/thermal/thermal_message/sconfig` updated.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use thermal_ffi::get_system_property;
use thermal_sysfs::read_int_file;
use thermal_types::{PowerMode, SconfigId};

const SETTINGS_SYSTEM_XML: &str = "/data/system/users/0/settings_system.xml";
const SETTINGS_GLOBAL_XML: &str = "/data/system/users/0/settings_global.xml";
const SCONFIG_PATH: &str = "/sys/class/thermal/thermal_message/sconfig";

pub struct ColorOsSceneManager {
    pub power_mode: PowerMode,
    pub active_sconfig: SconfigId,
    pub foreground_pkg: String,
    pub usb_online: bool,
    pub screen_on: bool,
    pub charger_temp_mc: i32,
    pub cpu_nolimit_temp_mc: i32,

    sys_xml_mtime: Option<SystemTime>,
    glb_xml_mtime: Option<SystemTime>,
    cached_high_perf: bool,
    cached_low_power: bool,
    cached_super_save: bool,

    /// Tracks the last `sconfig` value we wrote to sysfs so we can distinguish
    /// our own sync writes from an external override write.
    last_written_sconfig: Option<i32>,
    external_override: Option<(SconfigId, String)>, // (override_id, foreground_pkg_at_override)
}

impl Default for ColorOsSceneManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorOsSceneManager {
    pub fn new() -> Self {
        Self {
            power_mode: PowerMode::Balanced,
            active_sconfig: SconfigId::NORMAL,
            foreground_pkg: String::new(),
            usb_online: false,
            screen_on: true,
            charger_temp_mc: 0,
            cpu_nolimit_temp_mc: 0,
            sys_xml_mtime: None,
            glb_xml_mtime: None,
            cached_high_perf: false,
            cached_low_power: false,
            cached_super_save: false,
            last_written_sconfig: None,
            external_override: None,
        }
    }

    /// Polls hardware/ColorOS state and returns `Some((new_sconfig, new_power_mode))`
    /// whenever the active thermal profile needs to hot-switch.
    pub fn refresh(&mut self, force_initial: bool) -> Option<(SconfigId, PowerMode)> {
        // `usb_monitor`: an unreadable node is state -22, which still counts as online.
        self.usb_online = read_int_file(Path::new("/sys/class/thermal/thermal_message/usb_online"))
            .unwrap_or(-22)
            != 0;

        self.screen_on = read_int_file(Path::new("/sys/class/thermal/thermal_message/screen_state"))
            .unwrap_or(1)
            != 0;

        // `charger_temp_thread`: a value in 0..=8 is a level in degC; anything else is ignored.
        if let Some(level @ 0..=8) =
            read_int_file(Path::new("/sys/class/thermal/thermal_message/charger_temp"))
        {
            self.charger_temp_mc = level as i32 * 1000;
        }

        self.cpu_nolimit_temp_mc =
            read_int_file(Path::new("/sys/class/thermal/thermal_message/cpu_nolimit_temp"))
                .unwrap_or(0);

        let new_pm = self.detect_coloros_power_mode();
        let fg_pkg = detect_foreground_package();

        // Clear external sconfig override if the user switched foreground apps
        if let Some((_, ref ovr_pkg)) = self.external_override {
            if !fg_pkg.is_empty() && &fg_pkg != ovr_pkg {
                self.external_override = None;
            }
        }

        // Check if an external writer modified /sys/class/thermal/thermal_message/sconfig
        if !force_initial {
            if let Some(sysfs_sc) = read_int_file(Path::new(SCONFIG_PATH)) {
                if self.last_written_sconfig.map_or(false, |w| w != sysfs_sc) && sysfs_sc >= 0 {
                    // Ignore stale boot `27` when screen is on and not charging
                    if !(sysfs_sc == 27 && !self.usb_online) {
                        self.external_override = Some((SconfigId(sysfs_sc), fg_pkg.clone()));
                        self.last_written_sconfig = Some(sysfs_sc);
                    }
                }
            }
        }

        self.foreground_pkg = fg_pkg;

        let desired_sc = if let Some((ovr, _)) = self.external_override {
            ovr
        } else {
            classify_scenario(&self.foreground_pkg, new_pm, self.usb_online, self.screen_on)
        };

        if force_initial || desired_sc != self.active_sconfig || new_pm != self.power_mode {
            self.active_sconfig = desired_sc;
            self.power_mode = new_pm;
            self.sync_sconfig_sysfs(desired_sc.0);
            Some((desired_sc, new_pm))
        } else {
            None
        }
    }

    fn sync_sconfig_sysfs(&mut self, val: i32) {
        self.last_written_sconfig = Some(val);
        let _ = fs::write(SCONFIG_PATH, val.to_string());
    }

    fn detect_coloros_power_mode(&mut self) -> PowerMode {
        // Optional direct property override for quick runtime testing (`persist.vendor.nish.power_mode`)
        if let Some(ovr) = get_system_property("persist.vendor.nish.power_mode") {
            match ovr.as_str() {
                "high" | "perf" | "high_performance" => return PowerMode::HighPerformance,
                "low" | "powersave" | "low_power" => return PowerMode::LowPower,
                "super" | "endurance" => return PowerMode::SuperEndurance,
                "balanced" | "normal" => return PowerMode::Balanced,
                _ => {}
            }
        }

        // Re-scan ColorOS settings_system.xml only when its mtime changes
        if let Ok(meta) = fs::metadata(SETTINGS_SYSTEM_XML) {
            let mtime = meta.modified().ok();
            if mtime != self.sys_xml_mtime || self.sys_xml_mtime.is_none() {
                self.sys_xml_mtime = mtime;
                if let Ok(bytes) = fs::read(SETTINGS_SYSTEM_XML) {
                    self.cached_high_perf =
                        xml_or_abx_flag_is_one(&bytes, b"high_performance_mode_on");
                    self.cached_super_save =
                        xml_or_abx_flag_is_one(&bytes, b"super_powersave_mode_state")
                            || xml_or_abx_flag_is_one(&bytes, b"super_endurance_mode_state");
                }
            }
        }

        // Re-scan ColorOS settings_global.xml only when its mtime changes
        if let Ok(meta) = fs::metadata(SETTINGS_GLOBAL_XML) {
            let mtime = meta.modified().ok();
            if mtime != self.glb_xml_mtime || self.glb_xml_mtime.is_none() {
                self.glb_xml_mtime = mtime;
                if let Ok(bytes) = fs::read(SETTINGS_GLOBAL_XML) {
                    self.cached_low_power = xml_or_abx_flag_is_one(&bytes, b"low_power");
                }
            }
        }

        if self.cached_super_save {
            PowerMode::SuperEndurance
        } else if self.cached_low_power {
            PowerMode::LowPower
        } else if self.cached_high_perf {
            PowerMode::HighPerformance
        } else {
            PowerMode::Balanced
        }
    }
}

/// Checks whether a boolean/integer Android setting key (`high_performance_mode_on`,
/// `low_power`, etc.) is set to `"1"` in either plain XML or Android Binary XML (`ABX\0`).
pub fn xml_or_abx_flag_is_one(buf: &[u8], key: &[u8]) -> bool {
    let mut pos = 0;
    while pos + key.len() < buf.len() {
        let Some(rel) = find_subslice(&buf[pos..], key) else {
            break;
        };
        let after = pos + rel + key.len();
        let window_end = (after + 48).min(buf.len());
        let window = &buf[after..window_end];

        // Plain XML: `name="high_performance_mode_on" value="1"`
        if let Some(vpos) = find_subslice(window, b"value=\"") {
            let val_idx = vpos + 7;
            if val_idx < window.len() {
                return window[val_idx] == b'1';
            }
        }
        // Android Binary XML (ABX): `name` string followed within ~24 bytes by `value`
        // length-prefixed UTF-8 `\x00\x011` or `\x00\x010`
        if let Some(apos) = find_subslice(window, b"value") {
            let tail = &window[apos + 5..];
            for i in 0..tail.len().saturating_sub(2) {
                if tail[i] == 0 && tail[i + 1] == 1 {
                    if tail[i + 2] == b'1' {
                        return true;
                    }
                    if tail[i + 2] == b'0' {
                        return false;
                    }
                }
            }
        }
        pos = after;
    }
    false
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Reads the top foreground package using `/dev/cpuset/top-app/cgroup.procs` and
/// ColorOS `/proc/oplus_power/top_process`.
fn detect_foreground_package() -> String {
    // 1. Check /dev/cpuset/top-app/cgroup.procs (exact foreground app PIDs)
    if let Ok(procs) = fs::read_to_string("/dev/cpuset/top-app/cgroup.procs") {
        // Walk in reverse (newest/active UI process last)
        for pid_str in procs.lines().rev() {
            let pid = pid_str.trim();
            if pid.is_empty() {
                continue;
            }
            let cmd_path = format!("/proc/{pid}/cmdline");
            if let Ok(raw) = fs::read(&cmd_path) {
                let first = raw.split(|&b| b == 0).next().unwrap_or(&[]);
                let pkg = String::from_utf8_lossy(first).trim().to_string();
                if is_app_package(&pkg) {
                    return pkg;
                }
            }
        }
    }

    // 2. Fallback to ColorOS /proc/oplus_power/top_process (`<pid> <score> <comm_suffix>`)
    if let Ok(top) = fs::read_to_string("/proc/oplus_power/top_process") {
        for line in top.lines() {
            let mut parts = line.split_whitespace();
            if let Some(pid) = parts.next() {
                let cmd_path = format!("/proc/{pid}/cmdline");
                if let Ok(raw) = fs::read(&cmd_path) {
                    let first = raw.split(|&b| b == 0).next().unwrap_or(&[]);
                    let pkg = String::from_utf8_lossy(first).trim().to_string();
                    if is_app_package(&pkg) {
                        return pkg;
                    }
                }
            }
        }
    }

    String::new()
}

fn is_app_package(pkg: &str) -> bool {
    if pkg.len() < 4 || !pkg.contains('.') || pkg.starts_with('/') {
        return false;
    }
    !matches!(
        pkg,
        "com.android.systemui"
            | "system_server"
            | "surfaceflinger"
            | "com.oplus.launcher"
            | "com.android.launcher"
            | "com.oplus.exsystemservice"
    )
}

/// Classifies ColorOS foreground package + power mode + hardware state into the
/// optimal Xiaomi `SconfigId`.
pub fn classify_scenario(
    pkg: &str,
    power_mode: PowerMode,
    usb_online: bool,
    screen_on: bool,
) -> SconfigId {
    let p = pkg.to_ascii_lowercase();
    let is_low = matches!(power_mode, PowerMode::LowPower | PowerMode::SuperEndurance);
    let is_high = power_mode == PowerMode::HighPerformance;

    if !screen_on && usb_online {
        return SconfigId::CHARGE;
    }

    // Benchmarks -> NoLimits + Dynamic TTJ
    if ["antutu", "geekbench", "3dmark", "gfxbench", "burnout", "cpdth"]
        .iter()
        .any(|k| p.contains(k))
    {
        return SconfigId::NOLIMITS;
    }

    // Genshin Impact / Honkai Star Rail
    if ["genshin", "yuanshen", "hk4e"].iter().any(|k| p.contains(k)) {
        return if is_low { SconfigId::HP_MGAME } else { SconfigId::YUANSHEN };
    }
    if ["hkrpg", "starrail", "xingtie"].iter().any(|k| p.contains(k)) {
        return if is_low { SconfigId::HP_MGAME } else { SconfigId::XINGTIE };
    }

    // Heavy / Competitive Games
    if [
        "com.pubg",
        "bgmi",
        "garena.game",
        "freefire",
        "tencent.tmgp",
        "tencent.ig",
        "activision",
        "callofduty",
        "mobile.legends",
        "epicgames.fortnite",
        "mojang.minecraft",
        "roblox",
        "kurogame",
        "wuthering",
        "valorant",
        "arknights",
        "apexlegends",
        "carxtech",
    ]
    .iter()
    .any(|k| p.contains(k))
    {
        return if is_low { SconfigId::HP_MGAME } else { SconfigId::MGAME };
    }

    // Camera
    if ["oplus.camera", "android.camera", "snapcam", "googlecamera", "gcam"]
        .iter()
        .any(|k| p.contains(k))
    {
        return SconfigId::CAMERA;
    }

    // Voice / Video Call
    if ["incallui", "google.android.dialer", "android.phone"]
        .iter()
        .any(|k| p.contains(k))
    {
        return SconfigId::PHONE;
    }
    if ["zoom.videomeetings", "apps.meetings", "microsoft.teams"]
        .iter()
        .any(|k| p.contains(k))
    {
        return SconfigId::VIDEOCHAT;
    }

    // Navigation
    if ["apps.maps", "waze", "autonavi", "baidumap"]
        .iter()
        .any(|k| p.contains(k))
    {
        return if is_high {
            SconfigId::PER_NAVIGATION
        } else {
            SconfigId::NAVIGATION
        };
    }

    // Video & Streaming
    if [
        "android.youtube",
        "netflix",
        "primevideo",
        "hotstar",
        "disney",
        "bilibili",
        "zhiliaoapp.musically",
        "ss.android.ugc",
        "videolan.vlc",
        "mxtech.videoplayer",
    ]
    .iter()
    .any(|k| p.contains(k))
    {
        return if is_high {
            SconfigId::PER_VIDEO
        } else {
            SconfigId::VIDEO
        };
    }

    // Idle / General Apps
    if is_low {
        SconfigId::HP_NORMAL
    } else if is_high {
        SconfigId::PER_NORMAL
    } else if usb_online {
        SconfigId::CHARGE
    } else {
        SconfigId::NORMAL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_coloros_scenes_and_power_modes() {
        assert_eq!(
            classify_scenario("com.pubg.imobile", PowerMode::Balanced, false, true),
            SconfigId::MGAME
        );
        assert_eq!(
            classify_scenario("com.pubg.imobile", PowerMode::LowPower, false, true),
            SconfigId::HP_MGAME
        );
        assert_eq!(
            classify_scenario("com.oplus.camera", PowerMode::Balanced, false, true),
            SconfigId::CAMERA
        );
        assert_eq!(
            classify_scenario("org.telegram.messenger", PowerMode::HighPerformance, false, true),
            SconfigId::PER_NORMAL
        );
        assert_eq!(
            classify_scenario("org.telegram.messenger", PowerMode::LowPower, false, true),
            SconfigId::HP_NORMAL
        );
        assert_eq!(
            classify_scenario("", PowerMode::Balanced, true, false),
            SconfigId::CHARGE
        );
    }

    #[test]
    fn parses_plain_and_abx_setting_flags() {
        let xml = br#"<setting id="1" name="high_performance_mode_on" value="1" package="android" />"#;
        assert!(xml_or_abx_flag_is_one(xml, b"high_performance_mode_on"));

        let abx = b"\x00\x18high_performance_mode_on\x22\x00\x05value\x00\x011";
        assert!(xml_or_abx_flag_is_one(abx, b"high_performance_mode_on"));
    }
}
