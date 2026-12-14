//! `algo_type monitor` (mi_thermald `monitor_timer_expires`, `algo_ss_v_monitor.c`):
//! per-tier hysteresis (`trig`/`clr`), normal and `reverse`. Also used by `sic`.

use thermal_sysfs::{DeviceManager, SensorManager};
use thermal_types::MonitorRule;

pub fn evaluate_hysteresis(
    temp: i32,
    trig: &[i32],
    clr: &[i32],
    reverse: bool,
    thresh_state: &mut [bool],
) -> Option<usize> {
    let cnt = trig.len().min(clr.len()).min(thresh_state.len());
    if cnt == 0 {
        return None;
    }

    if reverse {
        for i in 0..cnt {
            if temp <= trig[i] && !thresh_state[i] {
                thresh_state[i] = true;
            }
            if temp >= clr[i] && thresh_state[i] {
                thresh_state[i] = false;
            }
        }
        let mut first_inactive: isize = -1;
        for i in (0..cnt).rev() {
            if !thresh_state[i] {
                first_inactive = i as isize;
                break;
            }
        }
        let idx = (first_inactive + 1) as usize;
        if idx < cnt { Some(idx) } else { None }
    } else {
        for i in (0..cnt).rev() {
            if temp >= trig[i] && !thresh_state[i] {
                thresh_state[i] = true;
            }
            if temp <= clr[i] && thresh_state[i] {
                thresh_state[i] = false;
            }
        }
        let mut active_len = 0usize;
        for &st in &thresh_state[..cnt] {
            if !st {
                break;
            }
            active_len += 1;
        }
        if active_len > 0 {
            Some(active_len - 1)
        } else {
            None
        }
    }
}

/* ============================================================================
 * 1. Monitor Algorithm (`algo_type monitor`)
 * ============================================================================ */
#[derive(Debug, Clone)]
pub struct MonitorState {
    pub rule: MonitorRule,
    pub thresh_state: Vec<bool>,
    pub last_idx: Option<usize>,
    pub next_due_ms: u64,
}

impl MonitorState {
    pub fn new(rule: MonitorRule, now_ms: u64) -> Self {
        let n = rule.trig.len();
        Self {
            rule,
            thresh_state: vec![false; n],
            last_idx: None,
            next_due_ms: now_ms,
        }
    }

    pub fn tick(&mut self, now_ms: u64, sensors: &mut SensorManager, devs: &mut DeviceManager) {
        let temp = sensors.read_sensor_mc(&self.rule.sensor);
        self.evaluate(temp, devs);
        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }

    /// `monitor_timer_expires` body for one rule (also `update_special_cpu_limit`'s per-rule step).
    /// A virtual sensor's refresh period is itself a device (`[MONITOR-SENSOR0]` targets), so no
    /// special case is needed: the vote lands on that device and the engine reads it back.
    pub fn evaluate(&mut self, temp: i32, devs: &mut DeviceManager) {
        let idx = evaluate_hysteresis(
            temp,
            &self.rule.trig,
            &self.rule.clr,
            self.rule.reverse,
            &mut self.thresh_state,
        );
        self.last_idx = idx;
        for (d, dev) in self.rule.devices.iter().enumerate() {
            let mut target = match idx {
                Some(i) => self.rule.targets[i][d],
                None => devs.default_target_for(dev),
            };
            if target == 0 {
                if let Some(&top) = devs.discrete_levels_for(dev).first() {
                    target = top;
                }
            }
            devs.vote(dev, &self.rule.name, Some(target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn normal_and_reverse_hysteresis_work() {
        let trig = [30_000, 35_000, 40_000];
        let clr = [28_000, 33_000, 38_000];
        let mut st = [false; 3];

        assert_eq!(evaluate_hysteresis(29_000, &trig, &clr, false, &mut st), None);
        assert_eq!(evaluate_hysteresis(36_000, &trig, &clr, false, &mut st), Some(1));
        // Drops to 34°C -> stays in tier 1 because clr[1] is 33°C
        assert_eq!(evaluate_hysteresis(34_000, &trig, &clr, false, &mut st), Some(1));
        // Drops to 32.5°C -> clears tier 1, stays in tier 0
        assert_eq!(evaluate_hysteresis(32_500, &trig, &clr, false, &mut st), Some(0));

        // Reverse BCL rule: trig=[5], clr=[6]
        let r_trig = [5];
        let r_clr = [6];
        let mut r_st = [false; 1];
        assert_eq!(evaluate_hysteresis(15, &r_trig, &r_clr, true, &mut r_st), None);
        assert_eq!(evaluate_hysteresis(5, &r_trig, &r_clr, true, &mut r_st), Some(0));
        assert_eq!(evaluate_hysteresis(6, &r_trig, &r_clr, true, &mut r_st), None);
    }
}
