//! Screen-off / night idle mode (a port extension; mi_thermald has none, see docs/MI_THERMALD_MAPPING.md).
//!
//! `Active -> Pending(since) -> Idle` once the screen has been off and the charger unplugged for
//! `ENTER_DELAY_MS` of awake time; screen on or charger in returns to `Active` at once. While idle the
//! loop polls no faster than `POLL_FLOOR_MS` (unless the skin is at `HOT_MC`) and `VOTES` are voted as
//! voter `"idle"`: the usual arbitration (min for CPU caps, max for cooling states) means an idle vote
//! can only tighten a limit, so thermal protection from the profile always still applies.

/// Awake (CLOCK_MONOTONIC) time with the screen off and unplugged before idle starts.
pub const ENTER_DELAY_MS: u64 = 60_000;
/// Shortest wait while idle; rules and the scene poll run late, screen-on and charger arrive by inotify.
pub const POLL_FLOOR_MS: u64 = 15_000;
/// At or above this skin temperature the loop polls normally again (the idle votes stay).
pub const HOT_MC: i32 = 39_000;
/// Little cluster only: cpu2-7 paused through their `pause-cpuN` cooling devices (`hotplug_cpuN` in
/// thermald-devices.conf), cpu0-1 capped. The big-cluster caps only matter if a pause write fails.
/// CPU values are kHz, snapped down to the device's frequency levels.
pub const VOTES: &[(&str, i64)] = &[
    ("hotplug_cpu2", 1), ("hotplug_cpu3", 1), ("hotplug_cpu4", 1),
    ("hotplug_cpu5", 1), ("hotplug_cpu6", 1), ("hotplug_cpu7", 1),
    ("cpu0", 1_516_800), ("cpu2", 1_056_000), ("cpu5", 787_200), ("cpu7", 633_600),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleState {
    Active,
    Pending(u64),
    Idle,
}

impl IdleState {
    pub fn next(self, screen_on: bool, usb_online: bool, now_ms: u64, enter_delay_ms: u64) -> Self {
        if screen_on || usb_online {
            return Self::Active;
        }
        match self {
            Self::Active => Self::Pending(now_ms),
            Self::Pending(since) if now_ms.saturating_sub(since) >= enter_delay_ms => Self::Idle,
            s => s,
        }
    }

    /// When a `Pending` state turns into `Idle`, for the loop's deadline list.
    pub fn deadline_ms(self, enter_delay_ms: u64) -> Option<u64> {
        match self {
            Self::Pending(since) => Some(since + enter_delay_ms),
            _ => None,
        }
    }
}

/// `value` snapped down to the highest level at or below it (levels descending); below the lowest
/// level gives the lowest; no levels leaves it unchanged.
pub fn snap_down(value: i64, levels: &[i64]) -> i64 {
    levels.iter().copied().find(|&l| l <= value).or(levels.last().copied()).unwrap_or(value)
}

/// Shortest wait the loop may arm: the floor while idle and not hot, otherwise `min_ms`.
pub fn wait_floor_ms(state: IdleState, skin_mc: i32, min_ms: u64) -> u64 {
    if state == IdleState::Idle && skin_mc < HOT_MC { POLL_FLOOR_MS.max(min_ms) } else { min_ms }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enters_after_delay_and_leaves_at_once() {
        let d = 60_000;
        let mut s = IdleState::Active.next(false, false, 1_000, d);
        assert_eq!(s, IdleState::Pending(1_000));
        assert_eq!(s.deadline_ms(d), Some(61_000));
        s = s.next(false, false, 60_999, d);
        assert_eq!(s, IdleState::Pending(1_000));
        s = s.next(false, false, 61_000, d);
        assert_eq!(s, IdleState::Idle);
        assert_eq!(s.next(true, false, 61_001, d), IdleState::Active);
        assert_eq!(s.next(false, true, 61_001, d), IdleState::Active);
        // A clock read that goes backwards must not panic or enter early.
        assert_eq!(IdleState::Pending(5_000).next(false, false, 1_000, d), IdleState::Pending(5_000));
    }

    #[test]
    fn charger_or_screen_keeps_active() {
        assert_eq!(IdleState::Active.next(false, true, 0, 0), IdleState::Active);
        assert_eq!(IdleState::Active.next(true, false, 0, 0), IdleState::Active);
    }

    #[test]
    fn snaps_to_level_at_or_below() {
        let lv = [2_016_000, 1_785_600, 1_075_200, 364_800];
        assert_eq!(snap_down(1_785_600, &lv), 1_785_600);
        assert_eq!(snap_down(1_500_000, &lv), 1_075_200);
        assert_eq!(snap_down(100_000, &lv), 364_800);
        assert_eq!(snap_down(9_999_999, &lv), 2_016_000);
        assert_eq!(snap_down(1, &[]), 1);
    }

    #[test]
    fn floor_only_when_idle_and_cool() {
        assert_eq!(wait_floor_ms(IdleState::Idle, 30_000, 50), POLL_FLOOR_MS);
        assert_eq!(wait_floor_ms(IdleState::Idle, HOT_MC, 50), 50);
        assert_eq!(wait_floor_ms(IdleState::Pending(0), 30_000, 50), 50);
        assert_eq!(wait_floor_ms(IdleState::Active, 30_000, 50), 50);
    }

    #[test]
    fn votes_never_touch_cpu0_1_pause_or_raise_anything() {
        assert!(VOTES.iter().all(|(d, _)| *d != "hotplug_cpu0" && *d != "hotplug_cpu1"));
        assert!(VOTES.iter().filter(|(d, _)| d.starts_with("hotplug_")).all(|&(_, v)| v == 1));
    }
}
