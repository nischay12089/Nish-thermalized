//! The app's charging controls (`scene.json` "charge"): a current cap and a stop-at-% limit, voted on
//! `thermal_fcc_override` (`wired_chg_curr`) as voter `"user"`. That device keeps the lowest vote, so the
//! profile's SIC loop still pulls the current lower when the phone is hot: the user can only slow charging.

use crate::scene::ChargePolicy;

pub const DEVICE: &str = "thermal_fcc_override";
pub const VOTER: &str = "user";
/// The driver rejects 0; a 1 mA cap stops charging (measured: about 400 mA to 14 mA within a second).
pub const STOP_UA: i64 = 1_000;
/// Charging resumes this many percent below the limit, so it doesn't stop and start at the line.
pub const RESUME_GAP: i32 = 3;

/// `top_speed`: the board's `smart_charge` driver (`/sys/class/xm_power/charger/smart_charge/`), SecurityCenter's
/// `WIRED_TOP_SPEED_FAST`/"Side Road Charge" boost (`ChargeFeatureFragment`, `Q5.a.v()`). Independent of `DEVICE`
/// above: this is not a cooling-device vote, it is the exact command SecurityCenter writes, bit 0 is the enable
/// flag and bit 10 is always set in both states.
/// shortcut: live-tested (both a weak cable and a real PD charger) and this write alone produced no measurable
/// change in `current_now`/`wired_chg_curr`, and the file didn't even read back what was last written. Shipped
/// anyway because it exactly matches stock SecurityCenter's own write and the driver's own `store()` rejects or
/// ignores it rather than erroring, so it cannot make charging worse. Upgrade: find what SecurityCenter's native
/// IMiCharge call does beyond this file write (the real control may be a binder call, not a sysfs write at all),
/// see docs/HYPEROS_RE.md section 10 point 6.
const SMART_CHG_PATH: &str = "/sys/class/xm_power/charger/smart_charge/smart_chg";
const SMART_CHG_ON: &str = "1025";
const SMART_CHG_OFF: &str = "1024";

pub fn write_top_speed(enabled: bool) {
    let _ = std::fs::write(SMART_CHG_PATH, if enabled { SMART_CHG_ON } else { SMART_CHG_OFF });
}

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

#[cfg(test)]
mod tests {
    use super::*;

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
