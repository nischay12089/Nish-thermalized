//! ColorOS 17 Scenario & Power-Mode -> Xiaomi `sconfig` Controller.
//!
//! Bridges the gap between ColorOS 17 and the mi_thermald `sconfig` profiles:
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

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;
use thermal_ffi::{get_system_property, tlog_err, tlog_info, tlog_warn};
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

    scene: SceneConfig,
    /// PifManager's Thermal tab table (its own data dir, rootless); beats `scene_path` while it exists.
    app_scene_path: PathBuf,
    scene_path: PathBuf,
    scene_stamp: Option<(PathBuf, SystemTime)>,
    /// Logged once: the app's table exists but can't be read (usually a missing SELinux rule).
    app_scene_warned: bool,
    /// `ro.bootmode == charger` (`is_bootmode_match("charger")`).
    charger_mode: bool,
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
            scene: SceneConfig::builtin(),
            app_scene_path: PathBuf::from(APP_SCENE_JSON_PATH),
            scene_path: PathBuf::from(SCENE_JSON_PATH),
            scene_stamp: None,
            app_scene_warned: false,
            charger_mode: get_system_property("ro.bootmode").as_deref() == Some("charger"),
        }
    }

    /// Re-reads `scene.json` when its path or mtime changes: the app's copy first, then the vendor one.
    /// Neither present means the built-in copy; an invalid one is logged and the previous good table stays.
    fn reload_scene_config(&mut self) {
        if let Err(e) = fs::metadata(&self.app_scene_path) {
            if e.kind() != std::io::ErrorKind::NotFound && !self.app_scene_warned {
                self.app_scene_warned = true;
                tlog_warn!("can't read {}: {e}; using the vendor table", self.app_scene_path.display());
            }
        }
        let stamp = [&self.app_scene_path, &self.scene_path].into_iter().find_map(|p| {
            fs::metadata(p).and_then(|m| m.modified()).ok().map(|t| (p.clone(), t))
        });
        if stamp == self.scene_stamp {
            return;
        }
        self.scene_stamp = stamp.clone();
        let Some((path, _)) = stamp else {
            tlog_info!("no scene.json, using the built-in scene table");
            self.scene = SceneConfig::builtin();
            return;
        };
        match SceneConfig::load(&path) {
            Ok(cfg) => {
                tlog_info!("loaded {}", path.display());
                self.scene = cfg;
            }
            Err(e) => tlog_warn!("ignoring {}: {e}", path.display()),
        }
    }

    /// The app's charging controls from the loaded table.
    pub fn charge_policy(&self) -> ChargePolicy {
        self.scene.charge
    }

    /// Polls hardware/ColorOS state and returns `Some((new_sconfig, new_power_mode))`
    /// whenever the active thermal profile needs to hot-switch.
    pub fn refresh(&mut self, force_initial: bool) -> Option<(SconfigId, PowerMode)> {
        // `usb_monitor`: an unreadable node is state -22, which still counts as online.
        self.usb_online = read_int_file(Path::new("/sys/class/thermal/thermal_message/usb_online"))
            .unwrap_or(-22)
            != 0;

        // `devices_init`: in charger (power-off charging) mode the screen counts as off.
        self.screen_on = !self.charger_mode
            && read_int_file(Path::new("/sys/class/thermal/thermal_message/screen_state")).unwrap_or(1) != 0;

        // `charger_temp_thread`: a value in 0..=8 is a level in degC; anything else is ignored.
        if let Some(level @ 0..=8) =
            read_int_file(Path::new("/sys/class/thermal/thermal_message/charger_temp"))
        {
            self.charger_temp_mc = level as i32 * 1000;
        }

        self.cpu_nolimit_temp_mc =
            read_int_file(Path::new("/sys/class/thermal/thermal_message/cpu_nolimit_temp"))
                .unwrap_or(0);

        self.reload_scene_config();
        let detected_pm = self.detect_coloros_power_mode();
        let new_pm = self.scene.power_mode.unwrap_or(detected_pm);
        // With the screen off `classify` ignores the package, so skip the scan (it costs a pass over
        // top-app's pids and an SELinux denial on /proc/oplus_power every time).
        let fg_pkg = if self.screen_on { detect_foreground_package() } else { String::new() };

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
            let auto = self.scene.classify(
                &self.foreground_pkg,
                new_pm,
                self.usb_online,
                self.screen_on,
                GAME_OPTIMIZE,
                read_int_file(Path::new("/sys/class/power_supply/battery/temp")),
            );
            pick_forced(self.scene.force, auto, self.usb_online, self.screen_on)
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

    /// Screen on, no battery saver, no profile forced from PifManager: the built-in heat ladder owns the
    /// CPU/GPU caps and the per-app profile keeps only its other rules (charging, brightness, modem...).
    pub fn full_clocks(&self) -> bool {
        self.screen_on
            && self.scene.force.is_none()
            && !matches!(self.power_mode, PowerMode::LowPower | PowerMode::SuperEndurance)
    }

    fn sync_sconfig_sysfs(&mut self, val: i32) {
        self.last_written_sconfig = Some(val);
        let _ = fs::write(SCONFIG_PATH, val.to_string());
    }

    fn detect_coloros_power_mode(&mut self) -> PowerMode {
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

/// Reads the top foreground package from `/dev/cpuset/top-app/cgroup.procs`.
fn detect_foreground_package() -> String {
    // 1. /dev/cpuset/top-app/cgroup.procs: the focused app is its app-uid process at oom_score_adj 0.
    if let Ok(procs) = fs::read_to_string("/dev/cpuset/top-app/cgroup.procs") {
        let top: Vec<TopProc> = procs.lines().filter_map(|pid| read_top_proc(pid.trim())).collect();
        let pkg = pick_foreground(&top);
        if !pkg.is_empty() {
            return pkg;
        }
    }

    // ColorOS' /proc/oplus_power/top_process would be the fallback, but the mi_thermald domain may not
    // search /proc/oplus_power: every try was an SELinux denial (36 in the first minute after boot).
    String::new()
}

/// One `top-app` process: `(uid, oom_score_adj, first cmdline argument)`.
type TopProc = (u32, i32, String);

/// `top-app` also holds the app's isolated WebView/sandbox processes (uid 99000..99999, adj 1), the keyboard
/// (adj 100) and system processes. The focused app is the installed-app process (uid 10000..19999 of any user)
/// at adj 0; the newest pid wins a tie.
fn pick_foreground(procs: &[TopProc]) -> String {
    procs
        .iter()
        .rev()
        .find(|(uid, adj, name)| (10000..=19999).contains(&(uid % 100000)) && *adj == 0 && is_app_package(name))
        .map(|(_, _, name)| name.clone())
        .unwrap_or_default()
}

fn read_top_proc(pid: &str) -> Option<TopProc> {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let uid = status.lines().find_map(|l| l.strip_prefix("Uid:"))?.split_whitespace().next()?.parse().ok()?;
    let adj = fs::read_to_string(format!("/proc/{pid}/oom_score_adj")).ok()?.trim().parse().ok()?;
    let raw = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let name = String::from_utf8_lossy(raw.split(|&b| b == 0).next().unwrap_or(&[])).trim().to_string();
    Some((uid, adj, name))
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

const SCENE_JSON_PATH: &str = "/vendor/etc/scene.json";
/// Written by PifManager's Thermal tab (device-protected storage). mi_thermald may read `privapp_data_file`
/// and is an mlstrustedsubject, so no extra policy is needed for this path.
const APP_SCENE_JSON_PATH: &str = "/data/user_de/0/com.android.nishtools/files/scene.json";
/// Watched with inotify so a profile tap applies at once (the app writes a temp file and renames it).
pub(crate) const APP_SCENE_DIR: &str = "/data/user_de/0/com.android.nishtools/files";
const SCENE_JSON_MAX_BYTES: usize = 1 << 20;
const BUILTIN_SCENE_JSON: &str = include_str!("../../../deploy/scene.json");

/// Game Turbo optimisation is always on: games take the tgame family (HyperOS' `key_is_enable_optimize_game`).
const GAME_OPTIMIZE: Option<bool> = Some(true);

/// Applies the app's fixed profile (`"force_sconfig"`: No limits = 6, Gaming = 18, ...) on top of
/// `auto`, the scene the per-app table picked (already screen-off / cold-charge aware).
/// Forced whenever the screen is on (charging included: nolimits keeps its own SIC charge rule);
/// screen off returns to `auto`, i.e. idle or the cold-charge scene.
fn pick_forced(force: Option<i32>, auto: SconfigId, _usb_online: bool, screen_on: bool) -> SconfigId {
    match force {
        Some(id) if screen_on => SconfigId(id),
        _ => auto,
    }
}

/// One scene id plus the variants chosen by power mode and the Game Turbo switch.
struct Variant {
    scene: i32,
    performance: Option<i32>,
    optimize: Option<i32>,
    battery_saver: Option<i32>,
}

impl Variant {
    fn parse(o: &Value, what: &str) -> Result<Self, String> {
        let id = |key: &str| -> Result<Option<i32>, String> {
            match o.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(v) => match v.as_i64() {
                    Some(n @ 0..=9999) => Ok(Some(n as i32)),
                    _ => Err(format!("{what}: '{key}' must be an integer 0..9999")),
                },
            }
        };
        Ok(Self {
            scene: id("sconfig")?.ok_or_else(|| format!("{what}: missing 'sconfig'"))?,
            performance: id("performance")?,
            optimize: id("optimize")?,
            battery_saver: id("battery_saver")?,
        })
    }

    /// Precedence battery saver > Game Turbo optimisation > performance mode > base scene.
    fn pick(&self, perf: bool, saver: bool, optimize: bool) -> i32 {
        saver.then_some(self.battery_saver).flatten()
            .or(optimize.then_some(self.optimize).flatten())
            .or(perf.then_some(self.performance).flatten())
            .unwrap_or(self.scene)
    }
}

struct Rule {
    variant: Variant,
    exact: HashSet<String>,
    contains: Vec<String>,
}

/// The foreground-package classifier loaded from `scene.json` (schema in README.md).
pub struct SceneConfig {
    /// `"power_mode"`: the app's Balanced / Performance / Battery profile, replacing ColorOS detection.
    pub power_mode: Option<PowerMode>,
    /// `"force_sconfig"`: the app's fixed profile (No limits, Gaming, any id), see `pick_forced`.
    pub force: Option<i32>,
    idle: Variant,
    cold_charge: Option<(i32, i32)>, // (scene, battery temp below this, tenths of degC)
    rules: Vec<Rule>,
    /// `"charge"`: the app's charging speed cap and stop-at-% limit, see `charge.rs`.
    pub charge: ChargePolicy,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChargePolicy {
    pub max_ua: Option<i64>,
    pub limit_pct: Option<i32>,
    /// `"top_speed"`: ask the board's `smart_charge` driver for its boosted charge current, see `charge.rs`.
    pub top_speed: bool,
}

impl SceneConfig {
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > SCENE_JSON_MAX_BYTES {
            return Err("larger than 1 MiB".into());
        }
        let root: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if root.get("version").and_then(Value::as_i64) != Some(1) {
            return Err("'version' must be 1".into());
        }
        let strings = |v: &Value, what: &str| -> Result<Vec<String>, String> {
            v.as_array()
                .ok_or_else(|| format!("{what} must be an array"))?
                .iter()
                .map(|s| s.as_str().map(str::to_owned).ok_or_else(|| format!("{what} must hold strings")))
                .collect()
        };
        let idle = Variant::parse(root.get("idle").ok_or("missing 'idle'")?, "idle")?;
        let cold_charge = match root.get("cold_charge") {
            None => None,
            Some(o) => Some((
                Variant::parse(o, "cold_charge")?.scene,
                o.get("below_dc").and_then(Value::as_i64).ok_or("cold_charge: missing 'below_dc'")? as i32,
            )),
        };
        let power_mode = match root.get("power_mode") {
            None | Some(Value::Null) => None,
            Some(v) => Some(match v.as_str() {
                Some("balanced") => PowerMode::Balanced,
                Some("performance") => PowerMode::HighPerformance,
                Some("battery") => PowerMode::LowPower,
                _ => return Err("'power_mode' must be balanced, performance or battery".into()),
            }),
        };
        let force = match root.get("force_sconfig") {
            None | Some(Value::Null) => None,
            Some(v) => match v.as_i64() {
                Some(n @ 0..=9999) => Some(n as i32),
                _ => return Err("'force_sconfig' must be an integer 0..9999".into()),
            },
        };
        let charge = match root.get("charge") {
            None | Some(Value::Null) => ChargePolicy::default(),
            Some(o) => {
                let int = |k: &str, lo: i64, hi: i64| -> Result<Option<i64>, String> {
                    match o.get(k) {
                        None | Some(Value::Null) => Ok(None),
                        Some(v) => match v.as_i64() {
                            Some(n) if (lo..=hi).contains(&n) => Ok(Some(n)),
                            _ => Err(format!("charge: '{k}' must be an integer {lo}..{hi}")),
                        },
                    }
                };
                ChargePolicy {
                    max_ua: int("max_ma", 500, 30_000)?.map(|ma| ma * 1000),
                    limit_pct: int("limit", 50, 100)?.filter(|&p| p < 100).map(|p| p as i32),
                    top_speed: match o.get("top_speed") {
                        None | Some(Value::Null) => false,
                        Some(Value::Bool(b)) => *b,
                        _ => return Err("charge: 'top_speed' must be a bool".into()),
                    },
                }
            }
        };
        let mut rules = Vec::new();
        for (i, r) in root.get("scenes").and_then(Value::as_array).ok_or("missing 'scenes'")?.iter().enumerate() {
            let name = r.get("name").and_then(Value::as_str).unwrap_or("?");
            let what = format!("scene {i} ({name})");
            let variant = Variant::parse(r, &what)?;
            let exact: HashSet<String> =
                strings(r.get("packages").unwrap_or(&Value::Array(vec![])), &format!("{what} 'packages'"))?.into_iter().collect();
            let contains: Vec<String> = strings(r.get("keywords").unwrap_or(&Value::Array(vec![])), &format!("{what} 'keywords'"))?
                .iter()
                .map(|s| s.to_ascii_lowercase())
                .collect();
            if exact.is_empty() && contains.is_empty() {
                return Err(format!("{what}: needs 'packages' or 'keywords'"));
            }
            rules.push(Rule { variant, exact, contains });
        }
        Ok(Self { power_mode, force, idle, cold_charge, rules, charge })
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse(&text)
    }

    /// The copy of `deploy/scene.json` compiled into the binary. Never panics: if even that fails to
    /// parse, the engine runs with no rules (everything classifies as the idle scene).
    pub fn builtin() -> Self {
        Self::parse(BUILTIN_SCENE_JSON).unwrap_or_else(|e| {
            tlog_err!("built-in scene.json is invalid ({e}); no app rules");
            Self {
                power_mode: None,
                force: None,
                idle: Variant { scene: 0, performance: Some(50), optimize: None, battery_saver: Some(500) },
                cold_charge: None,
                charge: ChargePolicy::default(),
                rules: Vec::new(),
            }
        })
    }

    /// Maps the ColorOS foreground package and state onto the `sconfig` HyperOS' PowerKeeper would write.
    ///
    /// Follows `/odm/etc/setting.xml` (scene tree) plus `SwitchProcessor.mapToThermalId`; see docs/HYPEROS_RE.md.
    /// * screen off or locked matches only the wildcard rows: idle, or the cold-charge scene when the battery is cold;
    /// * `game_optimize` `None` means "follow performance mode" (HyperOS' default when nobody set it).
    pub fn classify(
        &self,
        pkg: &str,
        power_mode: PowerMode,
        usb_online: bool,
        screen_on: bool,
        game_optimize: Option<bool>,
        battery_temp_dc: Option<i32>,
    ) -> SconfigId {
        let perf = power_mode == PowerMode::HighPerformance;
        let saver = matches!(power_mode, PowerMode::LowPower | PowerMode::SuperEndurance);
        let optimize = game_optimize.unwrap_or(perf);
        let idle = self.idle.pick(perf, saver, false);

        if !screen_on {
            if let Some((scene, below)) = self.cold_charge {
                if usb_online && battery_temp_dc.is_some_and(|t| t < below) {
                    return SconfigId(scene);
                }
            }
            return SconfigId(idle);
        }

        // `ps` names a service process `pkg:service`; the scene tables key on the package.
        let exact = pkg.split(':').next().unwrap_or(pkg);
        let lower = exact.to_ascii_lowercase();
        self.rules
            .iter()
            .find(|r| r.exact.contains(exact) || r.contains.iter().any(|k| lower.contains(k.as_str())))
            .map_or(SconfigId(idle), |r| SconfigId(r.variant.pick(perf, saver, optimize)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use PowerMode::*;

    /// Screen on, no charger, game optimisation as `game_optimize`.
    fn sc(pkg: &str, pm: PowerMode, game_optimize: Option<bool>) -> i32 {
        SceneConfig::builtin().classify(pkg, pm, false, true, game_optimize, Some(300)).0
    }

    // Rows cite /odm/etc/setting.xml scenario ids; the final id goes through SwitchProcessor.mapToThermalId.
    #[test]
    fn games_follow_game_optimize_like_switch_processor() {
        // raw 18 (game) -> 19 unless optimise is on, then 18; raw 68 (per-game) -> 18 because 68 % 100 >= 50
        assert_eq!(sc("com.pubg.imobile", Balanced, Some(false)), 19);
        assert_eq!(sc("com.pubg.imobile", Balanced, Some(true)), 18);
        assert_eq!(sc("com.pubg.imobile", Balanced, None), 19);
        assert_eq!(sc("com.pubg.imobile", HighPerformance, None), 18);
        // an explicit "off" beats performance mode (getConfigMode: mIsEnableOptimize wins)
        assert_eq!(sc("com.pubg.imobile", HighPerformance, Some(false)), 19);
        // yuanshen group {19,69}: 20 when optimising else 19; xingtie {25,75}: 25 else 19
        assert_eq!(sc("com.miHoYo.GenshinImpact", Balanced, Some(false)), 19);
        assert_eq!(sc("com.miHoYo.GenshinImpact", Balanced, Some(true)), 20);
        assert_eq!(sc("com.HoYoverse.hkrpgoversea", Balanced, Some(false)), 19);
        assert_eq!(sc("com.miHoYo.hkrpg", Balanced, Some(true)), 25);
        assert_eq!(sc("com.pubg.imobile", LowPower, Some(true)), 501);
    }

    #[test]
    fn game_lists_match_exact_packages_and_strip_process_suffix() {
        // Game Turbo list entry that no substring rule knows
        assert_eq!(sc("com.kiloo.subwaysurf", Balanced, Some(false)), 19);
        assert_eq!(sc("com.pubg.imobile:service", Balanced, Some(false)), 19);
        assert_eq!(sc("org.telegram.messenger", Balanced, Some(false)), 0);
    }

    #[test]
    fn per_scenes_collapse_like_unperformance_group() {
        // unperfromance {51 55 56 59 60 62 65 66 67 77} -> id - 50; 50, 57, 61 stay
        assert_eq!(sc("com.antutu.ABenchMark", HighPerformance, None), 6);
        assert_eq!(sc("com.oplus.camera", HighPerformance, None), 15);
        assert_eq!(sc("com.baidu.BaiduMap", HighPerformance, None), 10);
        assert_eq!(sc("com.google.android.dialer", HighPerformance, None), 5);
        assert_eq!(sc("com.google.android.youtube", HighPerformance, None), 61);
        assert_eq!(sc("com.taobao.taobao", HighPerformance, None), 57);
        assert_eq!(sc("com.taobao.taobao", Balanced, None), 7);
        assert_eq!(sc("org.telegram.messenger", HighPerformance, None), 50);
        assert_eq!(sc("org.telegram.messenger", Balanced, None), 0);
    }

    #[test]
    fn screen_off_only_matches_wildcard_rows_and_cold_charge() {
        // setting.xml: every foreground row needs Screen=98, so a game with the screen off is `normal`
        let cfg = SceneConfig::builtin();
        let off = |pm, usb, temp| cfg.classify("com.pubg.imobile", pm, usb, false, Some(true), temp).0;
        assert_eq!(off(Balanced, true, Some(300)), 0);
        assert_eq!(off(HighPerformance, false, None), 50);
        // row 27: Screen=99 and LowTempCharge=1 (battery below 15 degC while charging)
        assert_eq!(off(Balanced, true, Some(120)), 27);
        assert_eq!(off(Balanced, false, Some(120)), 0);
    }

    #[test]
    fn battery_saver_is_a_port_extension() {
        assert_eq!(sc("org.telegram.messenger", LowPower, None), 500);
        assert_eq!(sc("com.oplus.camera", SuperEndurance, None), 15);
    }

    const MINI: &str = r#"{"version":1,"idle":{"sconfig":0,"performance":50},
        "scenes":[{"sconfig":42,"performance":43,"packages":["com.Foo"],"keywords":["Bar"]}]}"#;

    #[test]
    fn builtin_json_is_valid() {
        // would otherwise silently degrade to "no rules" at runtime
        assert!(SceneConfig::parse(BUILTIN_SCENE_JSON).is_ok());
    }

    #[test]
    fn custom_table_matches_packages_exactly_and_keywords_as_lowercase_substrings() {
        let c = SceneConfig::parse(MINI).unwrap();
        let sc = |pkg, pm| c.classify(pkg, pm, false, true, None, None).0;
        assert_eq!(sc("com.Foo", Balanced), 42);
        assert_eq!(sc("com.Foo:remote", HighPerformance), 43);
        assert_eq!(sc("com.foo", Balanced), 0); // packages are case-sensitive
        assert_eq!(sc("x.BAR.y", Balanced), 42); // keywords are lowercased on load
        assert_eq!(sc("other", LowPower), 0); // no battery_saver variant: falls back to the base id
    }

    #[test]
    fn forced_profile_applies_only_with_screen_on() {
        let auto = SconfigId(19);
        assert_eq!(pick_forced(Some(6), auto, false, true), SconfigId(6));
        assert_eq!(pick_forced(Some(6), auto, true, true), SconfigId(6)); // charging still forced
        assert_eq!(pick_forced(Some(6), SconfigId(27), true, false), SconfigId(27)); // screen off: cold charge kept
        assert_eq!(pick_forced(None, auto, false, true), auto);
    }

    #[test]
    fn profile_fields_parse() {
        let with = |extra: &str| SceneConfig::parse(&MINI.replacen('{', &format!("{{{extra},"), 1));
        let c = with(r#""power_mode":"battery","force_sconfig":6"#).unwrap();
        assert_eq!((c.power_mode, c.force), (Some(LowPower), Some(6)));
        let c = SceneConfig::parse(MINI).unwrap();
        assert_eq!((c.power_mode, c.force), (None, None));
        assert!(with(r#""power_mode":"turbo""#).is_err());
        assert!(with(r#""force_sconfig":-1"#).is_err());
    }

    #[test]
    fn charge_fields_parse() {
        let with = |extra: &str| SceneConfig::parse(&MINI.replacen('{', &format!("{{{extra},"), 1));
        let c = with(r#""charge":{"max_ma":3800,"limit":80}"#).unwrap();
        assert_eq!(c.charge, ChargePolicy { max_ua: Some(3_800_000), limit_pct: Some(80), top_speed: false });
        assert_eq!(with(r#""charge":{"limit":100}"#).unwrap().charge, ChargePolicy::default()); // 100% = off
        assert_eq!(SceneConfig::parse(MINI).unwrap().charge, ChargePolicy::default());
        assert!(with(r#""charge":{"max_ma":100}"#).is_err());
        assert!(with(r#""charge":{"limit":20}"#).is_err());
        let t = with(r#""charge":{"top_speed":true}"#).unwrap().charge;
        assert_eq!(t, ChargePolicy { max_ua: None, limit_pct: None, top_speed: true });
        assert!(with(r#""charge":{"top_speed":1}"#).is_err());
    }

    #[test]
    fn malformed_tables_are_rejected() {
        for bad in [
            "",
            "not json",
            r#"{"version":2,"idle":{"sconfig":0},"scenes":[]}"#,
            r#"{"version":1,"scenes":[]}"#,
            r#"{"version":1,"idle":{"sconfig":0}}"#,
            r#"{"version":1,"idle":{"sconfig":-1},"scenes":[]}"#,
            r#"{"version":1,"idle":{"sconfig":0},"scenes":[{"sconfig":1}]}"#,
            r#"{"version":1,"idle":{"sconfig":0},"scenes":[{"packages":["a"]}]}"#,
            r#"{"version":1,"idle":{"sconfig":0},"scenes":[{"sconfig":1,"packages":"a"}]}"#,
        ] {
            assert!(SceneConfig::parse(bad).is_err(), "accepted: {bad}");
        }
    }

    #[test]
    fn reload_follows_the_file_and_keeps_the_last_good_table() {
        let dir = std::env::temp_dir().join(format!("scene-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("scene.json");
        let _ = fs::remove_file(&path);
        let mut m = ColorOsSceneManager::new();
        m.app_scene_path = dir.join("app-scene.json");
        m.scene_path = path.clone();
        let sc = |m: &ColorOsSceneManager| m.scene.classify("com.Foo", Balanced, false, true, None, None).0;

        m.reload_scene_config(); // missing file: built-in table
        assert_eq!(sc(&m), 0);

        fs::write(&path, MINI).unwrap();
        m.reload_scene_config();
        assert_eq!(sc(&m), 42);

        // the app's table wins while it exists, the vendor one comes back when it is removed
        fs::write(&m.app_scene_path, MINI.replace("42", "77")).unwrap();
        m.reload_scene_config();
        assert_eq!(sc(&m), 77);
        fs::remove_file(&m.app_scene_path).unwrap();
        m.reload_scene_config();
        assert_eq!(sc(&m), 42);

        // a broken edit (new mtime) is ignored, the previous table stays
        std::thread::sleep(std::time::Duration::from_millis(30));
        fs::write(&path, "{ broken").unwrap();
        m.reload_scene_config();
        assert_eq!(sc(&m), 42);

        fs::remove_file(&path).unwrap(); // deleted: back to the built-in table
        m.reload_scene_config();
        assert_eq!(sc(&m), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn foreground_is_the_app_process_at_adj_zero_not_the_newest_pid() {
        let p = |uid, adj, name: &str| (uid, adj, name.to_string());
        // Order of /dev/cpuset/top-app/cgroup.procs from a real run: the sandbox is the newest pid.
        let top = [
            p(1000, -900, "system_server"),
            p(10448, 0, "skynet.cputhrottlingtest"),
            p(10311, 100, "com.google.android.inputmethod.latin"),
            p(99048, 1, "com.google.android.webview:sandboxed_process0:org.chromium.content.app"),
        ];
        assert_eq!(pick_foreground(&top), "skynet.cputhrottlingtest");
        // Isolated uid at adj 0 is still not an app; another user's app (uid 1010448) counts.
        assert_eq!(pick_foreground(&[p(99001, 0, "com.example.sandbox:isolated")]), "");
        assert_eq!(pick_foreground(&[p(1010448, 0, "com.pubg.imobile")]), "com.pubg.imobile");
        // Launcher at adj 0 is skipped by name, nothing else focused.
        assert_eq!(pick_foreground(&[p(10120, 0, "com.oplus.launcher")]), "");
    }

    #[test]
    fn parses_plain_and_abx_setting_flags() {
        let xml = br#"<setting id="1" name="high_performance_mode_on" value="1" package="android" />"#;
        assert!(xml_or_abx_flag_is_one(xml, b"high_performance_mode_on"));

        let abx = b"\x00\x18high_performance_mode_on\x22\x00\x05value\x00\x011";
        assert!(xml_or_abx_flag_is_one(abx, b"high_performance_mode_on"));
    }
}
