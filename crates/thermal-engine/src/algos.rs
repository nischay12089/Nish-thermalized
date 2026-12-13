//! Full thermal control algorithm state machines:
//! - `MonitorState` (`monitor`: normal & `reverse` hysteresis, multi-device `+` votes,
//!   and `[MONITOR-SENSOR0]` dynamic sensor timer rescaling)
//! - `StepWiseState` (`ss`: discrete 1-step-per-tick frequency stepping, fast-forward
//!   on `sconfig` switch, `cpu_nolimit_temp` gating, and QTI setpoint mode)
//! - `PidState` (`pid`: closed-loop proportional-integral-derivative controller)
//! - `SicState` (`sic`: 3-tap incremental PID Smart Intelligent Charging controller
//!   with `charger_temp * proportion / 100` screen-on offset)
//! - `ChronoState` (`chrono`: persistent multi-minute delayed countdown thresholds
//!   surviving `sconfig` transitions)
//! - `BoostController` (`thermal_message/boost` + `PerfBreak` XML temperature-tiered
//!   launch/scroll boosts with automatic timeout expiration)

use thermal_sysfs::{CoolingManager, SensorManager};
use thermal_types::{
    ChronoRule, MonitorRule, PerfBreakConfig, PidRule, PowerMode, SicRule, StepWiseRule,
};

/* ============================================================================
 * Shared Hysteresis Helper (exact match to mi_thermald 0x000a9000 & 0x000a9c10)
 * ============================================================================ */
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

    pub fn tick(&mut self, now_ms: u64, sensors: &mut SensorManager, cooling: &mut CoolingManager) {
        let temp = sensors.read_sensor_mc(&self.rule.sensor);
        let idx = evaluate_hysteresis(
            temp,
            &self.rule.trig,
            &self.rule.clr,
            self.rule.reverse,
            &mut self.thresh_state,
        );
        self.last_idx = idx;

        // Dynamic sensor polling timer rule (e.g. `[MONITOR-SENSOR0]` sensor == device)
        if self.rule.devices.len() == 1 && self.rule.devices[0] == self.rule.sensor {
            let new_poll_ms = match idx {
                Some(i) => self.rule.targets[i][0].max(500) as u32,
                None => 10_000,
            };
            sensors.set_dynamic_sensor_polling(&self.rule.sensor, new_poll_ms);
        } else {
            for (d_idx, dev) in self.rule.devices.iter().enumerate() {
                match idx {
                    Some(t_idx) => {
                        let target = self.rule.targets[t_idx][d_idx];
                        cooling.vote(dev, &self.rule.name, Some(target));
                    }
                    None => {
                        cooling.vote(dev, &self.rule.name, None);
                    }
                }
            }
        }

        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }
}

/* ============================================================================
 * 2. Step-Wise Algorithm (`algo_type ss`)
 * ============================================================================ */
#[derive(Debug, Clone)]
pub struct StepWiseState {
    pub rule: StepWiseRule,
    pub thresh_state: Vec<bool>,
    /// Per-device discrete level index (`0` = highest/unthrottled frequency).
    pub step_indices: Vec<usize>,
    pub qti_active: bool,
    pub last_idx: Option<usize>,
    pub next_due_ms: u64,
}

impl StepWiseState {
    pub fn new(rule: StepWiseRule, now_ms: u64) -> Self {
        let n_th = rule.trig.len();
        let n_dev = rule.devices.len();
        Self {
            rule,
            thresh_state: vec![false; n_th],
            step_indices: vec![0; n_dev],
            qti_active: false,
            last_idx: None,
            next_due_ms: now_ms,
        }
    }

    pub fn tick(
        &mut self,
        now_ms: u64,
        fast_forward: bool,
        cpu_nolimit_temp_mc: i32,
        sensors: &mut SensorManager,
        cooling: &mut CoolingManager,
    ) {
        let temp = sensors.read_sensor_mc(&self.rule.sensor);

        // QTI setpoint-based SS mode (`set_point` / `set_point_clr`)
        if let Some((sp, sp_clr, _max_lim)) = self.rule.qti_set_point {
            if temp >= sp {
                self.qti_active = true;
            } else if temp <= sp_clr {
                self.qti_active = false;
            }
            for (d_idx, dev) in self.rule.devices.iter().enumerate() {
                let levels = cooling.discrete_levels_for(dev).to_vec();
                if !levels.is_empty() {
                    if self.qti_active && temp > sp {
                        self.step_indices[d_idx] =
                            (self.step_indices[d_idx] + 1).min(levels.len() - 1);
                    } else if temp <= sp_clr && self.step_indices[d_idx] > 0 {
                        self.step_indices[d_idx] -= 1;
                    }
                    if self.step_indices[d_idx] == 0 {
                        cooling.vote(dev, &self.rule.name, None);
                    } else {
                        cooling.vote(dev, &self.rule.name, Some(levels[self.step_indices[d_idx]]));
                    }
                }
            }
            self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
            return;
        }

        // Xiaomi table-based SS mode with hysteresis + 1-step-per-tick discrete frequency stepping
        let idx = evaluate_hysteresis(
            temp,
            &self.rule.trig,
            &self.rule.clr,
            self.rule.reverse,
            &mut self.thresh_state,
        );
        self.last_idx = idx;

        for (d_idx, dev) in self.rule.devices.iter().enumerate() {
            let def_target = cooling.default_target_for(dev);
            let gated_idx = idx.filter(|&i| self.rule.trig[i] > cpu_nolimit_temp_mc);
            let desired = match gated_idx {
                Some(t_idx) => self.rule.targets[t_idx][d_idx],
                None => def_target,
            };

            let levels = cooling.discrete_levels_for(dev).to_vec();
            if !levels.is_empty() {
                let eff_desired = if desired <= 0 { levels[0] } else { desired };
                let cur_step = self.step_indices[d_idx].min(levels.len() - 1);

                let new_step = if fast_forward {
                    levels
                        .iter()
                        .position(|&f| f <= eff_desired)
                        .unwrap_or(levels.len() - 1)
                } else if levels[cur_step] > eff_desired {
                    (cur_step + 1).min(levels.len() - 1)
                } else if levels[cur_step] < eff_desired && cur_step > 0 {
                    cur_step - 1
                } else {
                    cur_step
                };

                self.step_indices[d_idx] = new_step;
                if new_step == 0 && gated_idx.is_none() {
                    cooling.vote(dev, &self.rule.name, None);
                } else {
                    cooling.vote(dev, &self.rule.name, Some(levels[new_step]));
                }
            } else {
                match gated_idx {
                    Some(_) => cooling.vote(dev, &self.rule.name, Some(desired)),
                    None => cooling.vote(dev, &self.rule.name, None),
                }
            }
        }

        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }
}

/* ============================================================================
 * 3. Closed-Loop PID Algorithm (`algo_type pid` from `thermal-engine-v2`)
 * ============================================================================ */
#[derive(Debug, Clone)]
pub struct PidState {
    pub rule: PidRule,
    pub active: bool,
    pub err_window: Vec<f32>,
    pub win_cursor: usize,
    pub prev_err_c: f32,
    pub current_cap: Option<i64>,
    pub next_due_ms: u64,
}

impl PidState {
    pub fn new(rule: PidRule, now_ms: u64) -> Self {
        let win_sz = rule.i_samples.max(1);
        Self {
            rule,
            active: false,
            err_window: vec![0.0; win_sz],
            win_cursor: 0,
            prev_err_c: 0.0,
            current_cap: None,
            next_due_ms: now_ms,
        }
    }

    pub fn tick(&mut self, now_ms: u64, sensors: &mut SensorManager, cooling: &mut CoolingManager) {
        let temp_mc = sensors.read_sensor_mc(&self.rule.sensor);
        let def_max = cooling.default_target_for(&self.rule.device);
        let levels = cooling.discrete_levels_for(&self.rule.device);
        let min_floor = levels.last().copied().unwrap_or(480_000);

        if !self.active && temp_mc >= self.rule.set_point_mc {
            self.active = true;
            self.err_window.fill(0.0);
            self.prev_err_c = 0.0;
            self.current_cap = Some(def_max);
        }

        if self.active {
            let err_c = (temp_mc - self.rule.set_point_mc) as f32 / 1000.0;
            let weighted_err = if err_c < 0.0 {
                err_c * self.rule.err_weight
            } else {
                err_c
            };

            self.err_window[self.win_cursor] = weighted_err;
            self.win_cursor = (self.win_cursor + 1) % self.err_window.len();
            let i_sum: f32 = self.err_window.iter().sum();
            let dt_s = (self.rule.polling_ms as f32 / 1000.0).max(0.1);
            let d_term = (weighted_err - self.prev_err_c) / dt_s;
            self.prev_err_c = weighted_err;

            let pid_out = (self.rule.p_const * weighted_err)
                + (self.rule.i_const * i_sum)
                + (self.rule.d_const * d_term);

            // Positive pid_out => above setpoint => reduce frequency cap
            let adj_khz =
                (pid_out * (self.rule.dev_units_per_calc as f32) * self.rule.freq_scale) as i64;
            let base = self.current_cap.unwrap_or(def_max);
            let mut next_cap = (base - adj_khz).clamp(min_floor, def_max);
            if let Some(lim) = self.rule.max_limit {
                if lim > 0 {
                    next_cap = next_cap.max(lim);
                }
            }

            if temp_mc <= self.rule.set_point_clr_mc && next_cap >= def_max {
                self.active = false;
                self.current_cap = None;
                cooling.vote(&self.rule.device, &self.rule.name, None);
            } else {
                self.current_cap = Some(next_cap);
                cooling.vote(&self.rule.device, &self.rule.name, Some(next_cap));
            }
        }

        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }
}

/* ============================================================================
 * 4. Smart Incremental Charging (`algo_type sic` from `mi_thermald`)
 * ============================================================================ */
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
        cooling: &mut CoolingManager,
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

                        (self.output_ua + delta).clamp(min_ua, max_ua)
                    };

                    self.output_ua = next_ua;
                    cooling.vote(dev, &self.rule.name, Some(next_ua));
                }
            }
        }

        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }
}

/* ============================================================================
 * 5. Persistent Chrono Algorithm (`algo_type chrono`)
 * ============================================================================ */
#[derive(Debug, Clone)]
pub struct ChronoState {
    pub rule: ChronoRule,
    pub armed_since_ms: Vec<Option<u64>>,
    pub fired: Vec<bool>,
    pub next_due_ms: u64,
}

impl ChronoState {
    pub fn new(rule: ChronoRule, now_ms: u64) -> Self {
        let n = rule.trig.len();
        Self {
            rule,
            armed_since_ms: vec![None; n],
            fired: vec![false; n],
            next_due_ms: now_ms,
        }
    }

    pub fn is_active(&self) -> bool {
        self.armed_since_ms.iter().any(|x| x.is_some()) || self.fired.iter().any(|&f| f)
    }

    pub fn tick(&mut self, now_ms: u64, sensors: &mut SensorManager, cooling: &mut CoolingManager) {
        let temp = sensors.read_sensor_mc(&self.rule.sensor);

        for t in 0..self.rule.trig.len() {
            let voter_key = format!("chrono:{}:{t}", self.rule.name);
            if temp >= self.rule.trig[t] && self.armed_since_ms[t].is_none() {
                self.armed_since_ms[t] = Some(now_ms);
            }
            if let Some(start_ms) = self.armed_since_ms[t] {
                let delay_ms = (self.rule.delay_mins[t] as u64) * 60_000;
                if !self.fired[t] && now_ms.saturating_sub(start_ms) >= delay_ms {
                    self.fired[t] = true;
                    for (d_idx, dev) in self.rule.devices.iter().enumerate() {
                        cooling.vote(dev, &voter_key, Some(self.rule.targets[t][d_idx]));
                    }
                }
            }
            if temp <= self.rule.clr[t] && (self.armed_since_ms[t].is_some() || self.fired[t]) {
                self.armed_since_ms[t] = None;
                self.fired[t] = false;
                for dev in &self.rule.devices {
                    cooling.vote(dev, &voter_key, None);
                }
            }
        }

        self.next_due_ms = now_ms + (self.rule.polling_ms as u64);
    }
}

/* ============================================================================
 * 6. Boost & PerfBreak Controller (`thermal_message/boost` + XML hints)
 * ============================================================================ */
#[derive(Debug, Default)]
pub struct BoostController {
    pub expires_at_ms: Option<u64>,
    pub active_spec: String,
}

impl BoostController {
    /// Applies a write to `/sys/class/thermal/thermal_message/boost` (either direct
    /// `boost:1 timeout:1500 cpu7:3206400` tokens or `PerfBreak` hint IDs `4224..4226`).
    pub fn handle_boost_message(
        &mut self,
        msg: &str,
        now_ms: u64,
        skin_temp_mc: i32,
        power_mode: PowerMode,
        perf_breaks: &[PerfBreakConfig],
        cooling: &mut CoolingManager,
    ) {
        let trimmed = msg.trim();
        if trimmed.is_empty() || trimmed == "boost:0" || trimmed == "0" {
            self.clear(cooling);
            return;
        }
        if cooling.is_boost_limited() {
            self.clear(cooling);
            return;
        }

        // Check if message specifies a PerfBreak Hint ID (e.g., "4225" or "hint:4224")
        let maybe_hint = trimmed
            .strip_prefix("hint:")
            .unwrap_or(trimmed)
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<i32>().ok());

        if let Some(hint_id) = maybe_hint {
            if let Some(cfg) = perf_breaks.iter().find(|c| c.hint == hint_id) {
                if let Some(tier) = cfg
                    .tiers
                    .iter()
                    .find(|t| skin_temp_mc <= t.trig_temp_mc)
                    .or_else(|| cfg.tiers.last())
                {
                    let spec_str = tier.targets[power_mode.boost_target_index()].clone();
                    self.apply_spec_tokens(&spec_str, now_ms, 1500, cooling);
                    return;
                }
            }
        }

        self.apply_spec_tokens(trimmed, now_ms, 2000, cooling);
    }

    fn apply_spec_tokens(
        &mut self,
        spec: &str,
        now_ms: u64,
        default_timeout_ms: u64,
        cooling: &mut CoolingManager,
    ) {
        let mut timeout_ms = default_timeout_ms;
        let mut enabled = true;

        for tok in spec.split_whitespace() {
            let Some((k, v)) = tok.split_once(':') else {
                continue;
            };
            match k {
                "boost" => {
                    enabled = v != "0";
                }
                "timeout" | "duration" => {
                    if let Ok(ms) = v.parse::<u64>() {
                        timeout_ms = ms.clamp(100, 15_000);
                    }
                }
                "cpu0" | "cpu2" | "cpu5" | "cpu7" | "gpu" => {
                    if let Ok(val) = v.parse::<i64>() {
                        cooling.set_boost_override(k, Some(val));
                    }
                }
                "cpulmh" => {
                    if let Ok(val) = v.parse::<i64>() {
                        cooling.set_boost_override("cpu-cluster3", Some(val));
                    }
                }
                _ => {}
            }
        }

        if !enabled {
            self.clear(cooling);
        } else {
            self.expires_at_ms = Some(now_ms + timeout_ms);
            self.active_spec = spec.to_string();
        }
    }

    pub fn check_expired(&mut self, now_ms: u64, cooling: &mut CoolingManager) {
        if let Some(exp) = self.expires_at_ms {
            if now_ms >= exp || cooling.is_boost_limited() {
                self.clear(cooling);
            }
        }
    }

    pub fn clear(&mut self, cooling: &mut CoolingManager) {
        if self.expires_at_ms.take().is_some() {
            self.active_spec.clear();
            cooling.clear_all_boost_overrides();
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
