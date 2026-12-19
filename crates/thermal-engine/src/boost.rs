//! `thermal_message/boost` handling (mi_thermald `boost_monitor` / `restore_expires`,
//! `algo_boost_report_ttj.c`). The kernel posts e.g. `boost:1 time:3000 cpu7:2956800 gpu:2 cpulmh`;
//! the daemon lifts the matching devices above their thermal target and restores them when the
//! one-shot timer expires (3 s when `time:` is absent) or on `boost:0`.
//!
//! The IPA branches (`ipa_tz_id != -1`) are not ported: this board has no `ipa` thermal zone.

use std::fs;

use thermal_sysfs::{BoostMode, DeviceManager};

const POWERSAVE_BOOST: &str = "/sys/powersave/boost";
const DEFAULT_TIMEOUT_MS: i64 = 3000;
const MAX_CPUS: usize = 32;
const CLUSTERS: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    /// `cpumask:<hex>`: a clear bit takes that CPU offline.
    CpuMask(u64),
    /// `cpulmh`: force `cpu-cluster0..4` to 0.
    ClusterRelease,
    /// `gpu:<level>`
    Gpu(i64),
    /// `cpuN:<kHz>`
    CpuFreq(usize, i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoostRequest {
    pub enable: bool,
    pub timeout_ms: i64,
    pub directives: Vec<Directive>,
}

/// C `atoi`: optional whitespace and sign, then leading digits, else 0.
fn atoi(s: &str) -> i64 {
    let s = s.trim_start();
    let (neg, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let v = digits.parse::<i64>().unwrap_or(0);
    if neg { -v } else { v }
}

/// C `strtol(s, NULL, 16)`.
fn strtol16(s: &str) -> u64 {
    let s = s.trim_start();
    let s = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
    let hex: String = s.chars().take_while(char::is_ascii_hexdigit).collect();
    u64::from_str_radix(&hex, 16).unwrap_or(0)
}

pub fn parse_boost_message(msg: &str) -> Option<BoostRequest> {
    let enable = atoi(&msg[msg.find("boost:")? + 6..]) != 0;
    let timeout_ms = msg.find("time:").map_or(0, |p| atoi(&msg[p + 5..]));
    let mut directives = Vec::new();
    for tok in msg.split(' ') {
        if !(tok.starts_with("cpu") || tok.starts_with("gpu")) {
            continue;
        }
        let colon = tok.find(':').map(|c| &tok[c + 1..]);
        if tok.starts_with("cpumask") {
            if let Some(v) = colon {
                directives.push(Directive::CpuMask(strtol16(v)));
            }
        } else if tok.starts_with("cpulmh") {
            directives.push(Directive::ClusterRelease);
        } else if tok.starts_with("gpu") {
            if let Some(v) = colon {
                directives.push(Directive::Gpu(atoi(v)));
            }
        } else if let Some(v) = colon {
            let id = atoi(&tok[3..]);
            if id >= 0 {
                directives.push(Directive::CpuFreq(id as usize, atoi(v)));
            }
        }
    }
    Some(BoostRequest { enable, timeout_ms, directives })
}

#[derive(Debug, Default)]
pub struct BoostController {
    /// When the active boost expires; part of the loop's deadline list so restore is on time.
    pub deadline_ms: Option<u64>,
}

fn set_power_save_boost(on: bool) {
    let _ = fs::write(POWERSAVE_BOOST, if on { "1" } else { "0" });
}

impl BoostController {
    pub fn handle_message(&mut self, msg: &str, now_ms: u64, devs: &mut DeviceManager) {
        if devs.is_boost_limited() {
            return;
        }
        let Some(req) = parse_boost_message(msg) else { return };
        if !req.enable {
            self.release(devs);
            return;
        }
        let timeout = if req.timeout_ms != 0 { req.timeout_ms } else { DEFAULT_TIMEOUT_MS };
        self.deadline_ms = Some(now_ms + timeout.max(0) as u64);
        set_power_save_boost(true);

        for d in &req.directives {
            match *d {
                Directive::CpuMask(mask) if mask != 0 => {
                    for cpu in 0..MAX_CPUS {
                        let offline = i64::from(mask & (1 << cpu) == 0);
                        devs.boost_set(&format!("hotplug_cpu{cpu}"), offline, BoostMode::Force);
                    }
                }
                Directive::CpuMask(_) => {}
                Directive::ClusterRelease => {
                    for c in 0..CLUSTERS {
                        devs.boost_set(&format!("cpu-cluster{c}"), 0, BoostMode::Force);
                    }
                }
                Directive::Gpu(v) => devs.boost_set("gpu", v, BoostMode::Lower),
                Directive::CpuFreq(cpu, khz) if khz != 0 => {
                    devs.boost_set(&format!("cpu{cpu}"), khz, BoostMode::Lift)
                }
                Directive::CpuFreq(..) => {}
            }
        }
    }

    pub fn check_expired(&mut self, now_ms: u64, devs: &mut DeviceManager) {
        if self.deadline_ms.is_some_and(|d| now_ms >= d) {
            self.release(devs);
        }
    }

    fn release(&mut self, devs: &mut DeviceManager) {
        self.deadline_ms = None;
        set_power_save_boost(false);
        for name in devs.boost_active_devices() {
            devs.boost_restore(&name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kernel_boost_message() {
        let r = parse_boost_message("boost:1 time:2500 cpumask:0xf cpulmh gpu:3 cpu7:2956800 cpu6:0\n").unwrap();
        assert!(r.enable);
        assert_eq!(r.timeout_ms, 2500);
        assert_eq!(
            r.directives,
            vec![
                Directive::CpuMask(0xf),
                Directive::ClusterRelease,
                Directive::Gpu(3),
                Directive::CpuFreq(7, 2_956_800),
                Directive::CpuFreq(6, 0),
            ]
        );
        assert!(!parse_boost_message("boost:0").unwrap().enable);
        assert!(parse_boost_message("nothing here").is_none());
    }
}
