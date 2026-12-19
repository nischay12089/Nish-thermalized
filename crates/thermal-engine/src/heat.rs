//! Built-in CPU/GPU ladder used with the screen on (`ColorOsSceneManager::full_clocks`) in place of the
//! active profile's CPU/GPU rules. Below 45 degC skin nothing is capped. At 45 and 48 degC only the top
//! frequency steps go (they cost the most power and heat for the least speed); from 51 degC a step every
//! 2 degC down to the stock floor at 59 degC (the HAL reports CRITICAL at 60). Each step clears 1 degC
//! below its trigger.

use crate::algo_monitor::evaluate_hysteresis;

pub const TRIG_MC: [i32; 7] = [45_000, 48_000, 51_000, 53_000, 55_000, 57_000, 59_000];
const CLR_MC: [i32; 7] = [44_000, 47_000, 50_000, 52_000, 54_000, 56_000, 58_000];

/// Per device, the cap at each step: kHz for CPU policies (snapped down to a real level), cooling state for gpu.
pub const LADDER: &[(&str, [i64; 7])] = &[
    ("cpu0", [2_016_000, 2_016_000, 2_016_000, 2_016_000, 1_785_600, 1_516_800, 1_190_400]),
    ("cpu2", [2_918_400, 2_803_200, 2_707_200, 2_323_200, 1_920_000, 1_401_600, 633_600]),
    ("cpu5", [2_707_200, 2_611_200, 2_496_000, 2_112_000, 1_824_000, 1_401_600, 633_600]),
    ("cpu7", [2_956_800, 2_841_600, 2_745_600, 2_515_200, 1_920_000, 1_228_800, 787_200]),
    ("gpu", [0, 1, 1, 2, 3, 4, 5]),
];

/// CPU/GPU limiters (frequency caps, cluster cooling, core pause): profile rules voting any of them are
/// dropped while the ladder is in charge.
pub fn owns(dev: &str) -> bool {
    let num = |p: &str| dev.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    dev == "gpu" || num("cpu") || num("cpu-cluster") || num("hotplug_cpu")
}

#[derive(Debug, Default)]
pub struct Heat {
    state: [bool; 7],
}

impl Heat {
    /// Current step for `skin_mc`, `None` below 45 degC.
    pub fn step(&mut self, skin_mc: i32) -> Option<usize> {
        evaluate_hysteresis(skin_mc, &TRIG_MC, &CLR_MC, false, &mut self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_cap_below_45_then_only_down_to_the_floor_by_59() {
        let mut h = Heat::default();
        assert_eq!(h.step(44_900), None);
        let mut last = None;
        for t in (51_000..=60_000).step_by(500) {
            let s = h.step(t);
            assert!(s >= last, "step went back up at {t}");
            last = s;
        }
        assert_eq!(h.step(59_000), Some(6));
        for (dev, caps) in LADDER {
            assert!(caps.windows(2).all(|w| if *dev == "gpu" { w[0] <= w[1] } else { w[0] >= w[1] }), "{dev}");
        }
    }

    #[test]
    fn owns_cpu_and_gpu_limiters_only() {
        for d in ["cpu0", "cpu7", "gpu", "cpu-cluster3", "hotplug_cpu4"] {
            assert!(owns(d), "{d}");
        }
        for d in ["cdsp", "battery", "thermal_fcc_override", "cpu", "gpu_x", "VIRTUAL-SENSOR0"] {
            assert!(!owns(d), "{d}");
        }
    }

    #[test]
    fn a_step_holds_until_1c_below_its_trigger() {
        let mut h = Heat::default();
        assert_eq!(h.step(53_100), Some(3));
        assert_eq!(h.step(52_500), Some(3));
        assert_eq!(h.step(51_900), Some(2));
        assert_eq!(h.step(45_500), Some(0));
        assert_eq!(h.step(44_000), None);
    }
}
