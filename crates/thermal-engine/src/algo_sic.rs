//! `algo_type sic` (mi_thermald `sic_timer_expires` / `update_sic_algo_info`,
//! `algo_sic_chrono.c`): incremental 3-tap PID on charge current.

use crate::algo_monitor::evaluate_hysteresis;
use thermal_sysfs::{DeviceManager, SensorManager};
use thermal_types::SicRule;

#[derive(Debug, Clone)]
pub struct SicState {
    pub rule: SicRule,
    pub thresh_state: Vec<bool>,
    pub sic_max_ma: Vec<i32>,
    pub sic_min_ma: Vec<i32>,
    pub output_ua: i64,
    pub last_idx: Option<usize>,
    pub next_due_ms: u64,
}

impl SicState {
    pub fn new(rule: SicRule, charger_temp_mc: i32, screen_on: bool, now_ms: u64) -> Self {
        let n = rule.trig.len();
        let def_ua = rule
            .max_ma
            .first()
            .map(|&m| (m as i64) * 1000)
            .unwrap_or(15_600_000);
        let mut st = Self {
            sic_max_ma: rule.max_ma.clone(),
            sic_min_ma: rule.min_ma.clone(),
            thresh_state: vec![false; n],
            output_ua: def_ua,
            rule,
            last_idx: None,
            next_due_ms: now_ms,
        };
        st.recompute_headroom_bounds(charger_temp_mc, screen_on);
        st
    }

    /// Exact port of `update_sic_algo_info()` (`0x000a92a4`).
    pub fn recompute_headroom_bounds(&mut self, charger_temp_mc: i32, screen_on: bool) {
        self.sic_max_ma = self.rule.max_ma.clone();
        self.sic_min_ma = self.rule.min_ma.clone();

        let mut offset = charger_temp_mc.max(0);
        if screen_on {
            offset = (self.rule.proportion * offset) / 100;
        }
        if offset == 0 {
            return;
        }

        let tier_cnt = self.rule.trig.len();
        for d in 0..self.rule.devices.len() {
            let mut first_target = 0;
            let mut first_max = 0;
            for i in 0..tier_cnt {
                if self.rule.target_temps[i][d] != 0 {
                    first_target = self.rule.target_temps[i][d];
                    first_max = self.rule.max_ma[i];
                    break;
                }
            }
            if first_target == 0 {
                continue;
            }
            let shifted_base = first_target + offset;
            for i in 1..tier_cnt {
                let cur_t = self.rule.target_temps[i][d];
                if cur_t == 0 {
                    continue;
                }
                if cur_t < shifted_base {
                    self.sic_max_ma[i] = self.sic_max_ma[i - 1];
                    self.sic_min_ma[i] = self.sic_min_ma[i - 1];
                } else {
                    let prev_t = self.rule.target_temps[i - 1][d];
                    if prev_t != 0 && prev_t < shifted_base {
                        self.sic_max_ma[i] = first_max;
                    }
                }
            }
        }
    }

    /// Exact port of `sic_timer_expires()` (`0x000a9c10`).
    pub fn tick(
        &mut self,
        now_ms: u64,
        usb_online: bool,
        sensors: &mut SensorManager,
        cooling: &mut DeviceManager,
    ) {
        let sample = sensors.sensor_history(&self.rule.sensor);
        let idx = evaluate_hysteresis(
            sample.last_mc,
            &self.rule.trig,
            &self.rule.clr,
            self.rule.reverse,
            &mut self.thresh_state,
        );
        self.last_idx = idx;

        for (d_idx, dev) in self.rule.devices.iter().enumerate() {
            match (usb_online, idx) {
                (false, _) | (_, None) => {
                    self.output_ua = cooling.default_target_for(dev);
                    cooling.vote(dev, &self.rule.name, None);
                }
                (true, Some(t_idx)) => {
                    let target_temp = self.rule.target_temps[t_idx][d_idx];
                    let max_ua = (self.sic_max_ma[t_idx] as i64) * 1000;
                    let min_ua = (self.sic_min_ma[t_idx] as i64) * 1000;

                    let next_ua = if target_temp == 0 {
                        max_ua
                    } else {
                        let ek = (target_temp - sample.last_mc) as i64;
                        let ek_1 = (target_temp - sample.lastx2_mc) as i64;
                        let ek_2 = (target_temp - sample.lastx3_mc) as i64;

                        let delta1 = self.rule.ks[t_idx] * (ek - ek_1);
                        let delta2 = self.rule.ki[t_idx] * ek;
                        let delta3 = self.rule.kc[t_idx] * (ek - 2 * ek_1 + ek_2);
                        let delta = (delta1 + delta2 + delta3) / 1000;

                        // max-then-min like C (`i64::clamp` would panic on a config with min > max)
                        (self.output_ua + delta).min(max_ua).max(min_ua)
                    };

                    self.output_ua = next_ua;
                    cooling.vote(dev, &self.rule.name, Some(next_ua));
                }
            }
        }

        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }
}

