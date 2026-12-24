//! The app's charging controls (`scene.json` "charge"): a current cap and a stop-at-% limit, voted on
//! `thermal_fcc_override` (`wired_chg_curr`) as voter `"user"`. That device keeps the lowest vote, so the
//! profile's SIC loop still pulls the current lower when the phone is hot: the user can only slow charging.

use crate::scene::ChargePolicy;
use thermal_types::{MonitorRule, SicRule};

pub const DEVICE: &str = "thermal_fcc_override";
/// The profiles' second charge limit: a level in the kernel's `wired_thermal` table (level 5 = 7 A, 11 = 2.5 A).
const LEVEL_DEVICE: &str = "battery";
pub const VOTER: &str = "user";
/// The driver rejects 0; a 1 mA cap stops charging (measured: about 400 mA to 14 mA within a second).
pub const STOP_UA: i64 = 1_000;
/// Charging resumes this many percent below the limit, so it doesn't stop and start at the line.
pub const RESUME_GAP: i32 = 3;

/// `top_speed`: charge by the stock No limits profile's battery-current (SIC) table, whatever profile is active.
/// Its curve keeps 15.6 A up to 35 degC skin and 8 A to 41.3 degC (normal: 10.6 A from 31.8, 5 A from 39.8),
/// and still cuts to 1 A at 44.5 degC. Not `smart_chg`: SecurityCenter's 1024|1 there is "Side Road Charge",
/// i.e. bypass charging while gaming, which charges the battery less, not faster (docs/HYPEROS_RE.md section 10).
pub const TOP_SPEED_SCONFIG: i32 = 6;

/// The vote for the current state; `stopped` carries the limit's hysteresis between calls.
pub fn vote(p: ChargePolicy, capacity: Option<i32>, usb_online: bool, stopped: &mut bool) -> Option<i64> {
    match (p.limit_pct, capacity) {
        (Some(limit), Some(c)) if usb_online => {
            if c >= limit {
                *stopped = true;
            } else if c <= limit - RESUME_GAP {
                *stopped = false;
            }
        }
        _ => *stopped = false,
    }
    if *stopped { Some(STOP_UA) } else { p.max_ua }
}

fn fcc(r: &SicRule) -> bool {
    r.devices.iter().any(|d| d == DEVICE)
}

/// Drops the `battery` level rule where a usable SIC rule already limits charging by the same skin sensor.
/// With the screen on that rule held normal charging to 7 A at 34 degC, 5 A at 36 and 2 A at 38.5, below the
/// chosen 33 W / 90 W / Top speed; the stock No limits profile has none. Profiles without a SIC rule (camera,
/// 4k, navigation, highfps) keep it: it is their only heat limit.
pub fn drop_level_rule(monitors: &mut Vec<MonitorRule>, sic: &[SicRule], usable: impl Fn(&SicRule) -> bool) {
    if sic.iter().any(|r| fcc(r) && usable(r)) {
        monitors.retain(|m| m.devices != [LEVEL_DEVICE]);
    }
}

/// Top speed: swap `active`'s charge-current rules for `top`'s. Returns false and changes nothing when the
/// active profile has none (charging there is already uncapped by SIC: adding one would slow it) or when a
/// replacement's sensor isn't registered (the rule would be dropped, leaving the battery with no heat cap).
pub fn swap_fcc_rules(active: &mut Vec<SicRule>, top: Vec<SicRule>, has_sensor: impl Fn(&str) -> bool) -> bool {
    let top: Vec<SicRule> = top.into_iter().filter(|r| fcc(r)).collect();
    if !active.iter().any(fcc) || top.is_empty() || !top.iter().all(|r| has_sensor(&r.sensor)) {
        return false;
    }
    active.retain(|r| !fcc(r));
    active.extend(top);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str, sensor: &str, dev: &str) -> SicRule {
        let v = Vec::new;
        SicRule { name: name.into(), sensor: sensor.into(), devices: vec![dev.into()], polling_ms: 1000,
            proportion: 0, trig: v(), clr: v(), target_temps: Vec::new(), ks: Vec::new(), ki: Vec::new(),
            kc: Vec::new(), max_ma: v(), min_ma: v(), reverse: false }
    }

    #[test]
    fn top_speed_swap() {
        let names = |r: &Vec<SicRule>| r.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        let top = || vec![rule("NL-BAT", "VS0", DEVICE), rule("NL-CPU", "VS0", "cpu7")];
        let mut a = vec![rule("BAT", "VS0", DEVICE), rule("CPU", "VS0", "cpu7")];
        assert!(swap_fcc_rules(&mut a, top(), |_| true));
        assert_eq!(names(&a), ["CPU", "NL-BAT"]); // CPU rule stays the profile's own
        let mut a = vec![rule("CPU", "VS0", "cpu7")]; // no battery rule: stays uncapped
        assert!(!swap_fcc_rules(&mut a, top(), |_| true));
        assert_eq!(names(&a), ["CPU"]);
        let mut a = vec![rule("BAT", "VS0", DEVICE)]; // replacement's sensor missing: keep the cap
        assert!(!swap_fcc_rules(&mut a, top(), |s| s != "VS0"));
        assert_eq!(names(&a), ["BAT"]);
    }

    #[test]
    fn level_rule_goes_only_when_sic_limits_charging() {
        let mon = |dev: &str| MonitorRule { name: dev.into(), sensor: "VS0".into(), devices: vec![dev.into()],
            polling_ms: 1000, trig: vec![], clr: vec![], targets: vec![], reverse: false };
        let left = |sic: &[SicRule], usable: bool| {
            let mut m = vec![mon("battery"), mon("modem_limit")];
            drop_level_rule(&mut m, sic, |_| usable);
            m.into_iter().map(|r| r.name).collect::<Vec<_>>()
        };
        assert_eq!(left(&[rule("BAT", "VS0", DEVICE)], true), ["modem_limit"]);
        // no SIC charge rule, or one that would be filtered out: the level rule is the only heat limit
        assert_eq!(left(&[rule("CPU", "VS0", "cpu7")], true), ["battery", "modem_limit"]);
        assert_eq!(left(&[rule("BAT", "VS0", DEVICE)], false), ["battery", "modem_limit"]);
    }

    #[test]
    fn caps_and_limit() {
        let p = ChargePolicy { max_ua: Some(3_800_000), limit_pct: Some(80), top_speed: false };
        let mut s = false;
        assert_eq!(vote(p, Some(79), true, &mut s), Some(3_800_000));
        assert_eq!(vote(p, Some(80), true, &mut s), Some(STOP_UA));
        assert_eq!(vote(p, Some(78), true, &mut s), Some(STOP_UA)); // inside the gap: stays stopped
        assert_eq!(vote(p, Some(77), true, &mut s), Some(3_800_000));
        assert_eq!(vote(p, Some(90), false, &mut s), Some(3_800_000)); // unplugged: nothing to stop
        assert_eq!(vote(p, None, true, &mut s), Some(3_800_000)); // capacity unreadable: never stop blind
        assert_eq!(vote(ChargePolicy::default(), Some(100), true, &mut s), None);
    }
}
