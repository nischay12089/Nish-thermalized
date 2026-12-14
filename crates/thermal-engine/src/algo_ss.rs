//! `algo_type ss` (mi_thermald `ss_timer_expires`, `algo_ss_v_monitor.c`).
//!
//! Stateless on `trig` (no `clr` hysteresis): the highest tier whose `trig` is reached wins
//! (lowest when `reverse`), gated by `cpu_nolimit_temp`. Discrete-level devices (CPU
//! frequencies) are stepped one level per tick toward the target; a profile switch
//! fast-forwards to the first level at or below it.

use thermal_sysfs::{DeviceManager, SensorManager};
use thermal_types::StepWiseRule;

#[derive(Debug, Clone)]
pub struct SsState {
    pub rule: StepWiseRule,
    /// `ss->step_idx`: one index per rule, shared by all of its discrete-level devices.
    step_idx: i32,
    pub last_idx: Option<usize>,
    pub next_due_ms: u64,
}

pub fn select_tier(temp: i32, trig: &[i32], reverse: bool) -> Option<usize> {
    let mut idx = None;
    if reverse {
        for i in (0..trig.len()).rev() {
            if temp <= trig[i] {
                idx = Some(i);
            } else {
                break;
            }
        }
    } else {
        for (i, &t) in trig.iter().enumerate() {
            if temp >= t {
                idx = Some(i);
            } else {
                break;
            }
        }
    }
    idx
}

/// One discrete-level step. Returns `(next step_idx, level to request)`; `None` releases to the default.
fn step_levels(levels: &[i64], mut step: i32, mut target: i64, fast_forward: bool) -> (i32, Option<i64>) {
    let cnt = levels.len() as i32;
    if target == 0 {
        target = levels[0];
    }
    if fast_forward {
        while step < cnt && levels[step.max(0) as usize] > target {
            step += 1;
        }
    }
    if step < cnt {
        let cur = levels[step.max(0) as usize];
        if cur > target {
            step += 1;
        } else if cur < target {
            step -= 1;
        }
    }
    step = step.clamp(-1, cnt - 1);
    if step < 0 {
        (0, None)
    } else {
        (step, Some(levels[step as usize]))
    }
}

impl SsState {
    pub fn new(rule: StepWiseRule, now_ms: u64) -> Self {
        Self { rule, step_idx: 0, last_idx: None, next_due_ms: now_ms }
    }

    pub fn tick(
        &mut self,
        now_ms: u64,
        fast_forward: bool,
        cpu_nolimit_temp: i32,
        sensors: &mut SensorManager,
        devs: &mut DeviceManager,
    ) {
        let temp = sensors.read_sensor_mc(&self.rule.sensor);
        let idx = select_tier(temp, &self.rule.trig, self.rule.reverse);
        self.last_idx = idx;

        for (d, dev) in self.rule.devices.iter().enumerate() {
            let def = devs.default_target_for(dev);
            let mut target = match idx {
                Some(i) if self.rule.trig[i] > cpu_nolimit_temp => self.rule.targets[i][d],
                _ => def,
            };
            let levels = devs.discrete_levels_for(dev);
            if !levels.is_empty() {
                let (next, lvl) = step_levels(levels, self.step_idx, target, fast_forward);
                self.step_idx = next;
                target = lvl.unwrap_or(def);
            }
            devs.vote(dev, &self.rule.name, Some(target));
        }
        self.next_due_ms = now_ms + self.rule.polling_ms as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_selection_is_stateless_and_ordered() {
        let trig = [40_000, 45_000, 50_000];
        assert_eq!(select_tier(39_999, &trig, false), None);
        assert_eq!(select_tier(45_000, &trig, false), Some(1));
        assert_eq!(select_tier(44_000, &trig, false), Some(0)); // no clr hysteresis
        assert_eq!(select_tier(60_000, &trig, false), Some(2));
        // reverse (lower is worse): trig ascending, most severe tier is index 0
        let r = [10, 20, 30];
        assert_eq!(select_tier(40, &r, true), None);
        assert_eq!(select_tier(25, &r, true), Some(2));
        assert_eq!(select_tier(5, &r, true), Some(0));
    }

    #[test]
    fn frequency_steps_one_level_per_tick_and_fast_forwards() {
        let lv = [3000, 2500, 2000, 1500];
        // one step per tick toward 1500
        let (s1, l1) = step_levels(&lv, 0, 1500, false);
        assert_eq!((s1, l1), (1, Some(2500)));
        let (s2, _) = step_levels(&lv, s1, 1500, false);
        assert_eq!(s2, 2);
        // fast-forward jumps straight to the first level <= target (+ no extra step)
        assert_eq!(step_levels(&lv, 0, 2000, true), (2, Some(2000)));
        // target above the top level releases to default and resets the index
        assert_eq!(step_levels(&lv, 0, 3500, false), (0, None));
        // target 0 means "unlimited" -> top level
        assert_eq!(step_levels(&lv, 0, 0, false), (0, Some(3000)));
    }
}
