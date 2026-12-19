# Kernel nodes (POCO F7, SM8735, ColorOS 17 vendor)

Inventory read from the phone on 2026-12-19 (read-only, `adb shell su`). The first table maps each device type mi_thermald's
`devices_init` / `thermald-devices.conf` drives onto this phone's nodes and says what the port does with it; the sections
after it list every node per area with mode, SELinux label, value, and whether the engine uses it or should.
Function-level mapping: [MI_THERMALD_MAPPING.md](MI_THERMALD_MAPPING.md).

Clusters: policy0 = cpu0-1 (364.8-2016 MHz), policy2 = cpu2-4 (480-3014.4), policy5 = cpu5-6 (480-2803.2),
policy7 = cpu7 (480-2956.8, boost OPPs to 3206.4). Governor walt. core_ctl manages cpu5-6 (max 2) and cpu7 (max 1).

## mi_thermald devices -> this phone

| mi_thermald device (setter) | node on this phone | label | port | idle mode |
|---|---|---|---|---|
| `cpuN` (`thermal_cpu_set_level`: `"cpuN <kHz>"`) | `/sys/class/thermal/thermal_message/cpu_limits` | sysfs_thermal | `devices.rs` `Actuator::CpuLimits`, levels from `policyN/scaling_available_frequencies` (+ boost OPPs) | votes cpu0 1516800, cpu2 1056000, cpu5 787200, cpu7 633600 |
| `cpuN` fallback (`std_cpu_set_level`) | `policyN/scaling_max_freq` | sysfs_devices_system_cpu (system rw) | used only if `cpu_limits` is missing | - |
| `hotplug_cpuN` (conf `cooling_name: pause-cpuN`) | `cooling_device{8,9,12,15,17,19,21,22}` = `pause-cpu0..7`, max_state 1 | sysfs_thermal | `devices.rs` generic `File` actuator (walt pause, not hotplug) | votes 1 on cpu2-7: little cluster only |
| `hotplug_cpuN` legacy (`hotplug_set_level`) | `cpuN/online` | sysfs_devices_system_cpu | only when the conf entry is absent (it is present) | - |
| `cpu-clusterN` (boost `ClusterRelease`) | `cooling_device` types `cpu-cluster0..3` | sysfs_thermal | boost directive only | - |
| `gpu` (conf, higher = more throttle) | `cooling_device39` type `gpu`, 0..10 | sysfs_thermal | profile votes via `devices.rs`; GPU at 264 MHz idle, kgsl power-collapses after 80 ms (`idle_timer`) | not needed |
| `thermal_fcc_override(2)` (SIC, uA) | `/sys/class/xm_power/charger/charger_thermal/wired_chg_curr{,2}` | sysfs path | `algo_sic.rs` votes uA (22 A default, select lower) | idle needs unplugged, SIC needs plugged |
| `battery`, `wireless_charge`, `wls_limit` (screen-encoded) | cooling devices of those names (battery = cooling_device36, 0..16) | sysfs_thermal | `devices.rs` `SCREEN_ENCODED` | - |
| `dynamic_ttj` | `trip_point_2_temp` of `gpu-0..5`, `cpu-*` zones | sysfs_thermal | `devices.rs` `apply_dynamic_ttj` | - |
| virtual-sensor polling device | memory | - | `devices.rs` `ensure_polling_device` | floor 15 s while idle |
| `boost_limit` | memory | - | `devices.rs` | - |
| `ipa-*`, `xring` boost, ATC/TTJ (`/sys/kernel/thermal/ttj`) | absent on this phone | - | n/a | - |

Inputs the port reads: zones by type (77 zones; `VIRTUAL-SENSOR0` members pa_therm0/1, quiet_therm, battery, wifi_therm,
charger_therm, cpu_therm), horae's `shell_front/frame/back`, `thermal_message/{screen_state,usb_online,charger_temp,cpu_nolimit_temp,
board_sensor_temp_comp,sconfig,boost,dynamic_tj}`, `power_supply/battery/{capacity,temp}`, `/sys/class/power_debug/temp_aware`.

Nodes worth knowing but not driven: `policy7/boost` (prime boost OPPs, 1), `cpuN/core_ctl/*`, `cpuN/cpuidle/stateN/disable`
(keep deep idle enabled), `kgsl-3d0/{max_pwrlevel,min_pwrlevel,idle_timer}`, `bus_dcvs/{DDR,LLCC,L3}/*` (the perf HAL and URCC own
the floors), `special_cpu_limit` (absent here; the engine's watch on it is a no-op).


---

## K_14 CPU inventory (POCO F7 / SM8735, ColorOS 17 vendor)

Read-only survey via `adb -s 6fdc2e3a shell su -c`. Nothing was written. Values are from the device at capture time (2026-12-19). Clusters: policy0 = little (cpu0-1), policy2 = mid (cpu2-4), policy5 = gold (cpu5-6), policy7 = prime (cpu7).

Legend: "Writable" = mode allows root or system write. "Engine" = Rust port reference (file:line under `Nish-thermalizer`). "Idle" = relevance to screen-off idle mode. (a) = thermal caps, (b) = screen-off idle.

### 1. cpufreq per-policy nodes

Labels: every `cpufreq/policyN/*` node is `u:object_r:sysfs_devices_system_cpu:s0`. Owner root unless noted.

| path | mode owner | label | current value (p0 / p2 / p5 / p7) | controls | writable | relevant | engine | should use? (why) |
|---|---|---|---|---|---|---|---|---|
| policy*/scaling_max_freq | rw-rw-r-- system system | sysfs_devices_system_cpu | 1785600 / 2323200 / 2208000 / 2284800 | per-cluster ceiling (kHz) | yes (system) | (a) primary cap, (b) lower | devices.rs:113,118-119 (fallback only, when cpu_limits absent) | Only as fallback. Engine prefers `thermal_message/cpu_limits` (devices.rs:15,31). Keep it that way. |
| policy*/scaling_min_freq | rw-rw-r-- system system | sysfs_devices_system_cpu | 441600 / 633600 / 480000 / 633600 | per-cluster floor | yes (system) | (b) raise floor not needed; can keep at hw min | no | no. Leave alone for idle. |
| policy0/scaling_governor | rw-rw-rw- root | sysfs_devices_system_cpu | walt | active governor | yes (any uid) | (b) possible switch to powersave | no | no. Changing governor fights walt tunables. |
| policy2,5,7/scaling_governor | rw-r--r-- root | sysfs_devices_system_cpu | walt | active governor | yes (root) | (b) | no | no. Same reason. |
| policy*/scaling_available_governors | r--r--r-- root | sysfs_devices_system_cpu | walt conservative powersave performance schedutil | governor list | read | no | no | no |
| policy*/scaling_available_frequencies | r--r--r-- root | sysfs_devices_system_cpu | p0 15 steps 364800-2016000; p2 22 steps 480000-3014400; p5 20 steps 480000-2803200; p7 20 steps 480000-2956800 | legal OPP table | read | (a) level snapping | devices.rs:112 via `read_levels`, 426-430 | yes. Engine builds descending level list from it. |
| policy*/scaling_boost_frequencies | r--r--r-- root | sysfs_devices_system_cpu | p0,p2,p5 empty; p7 3014400 3168000 3206400 | boost OPPs above avail table | read | (a) | devices.rs:428 (merged into level list) | yes, but see p7 note: boost enabled, so these levels are reachable. Exclude for idle. |
| policy*/scaling_cur_freq | r--r--r-- root | sysfs_devices_system_cpu | 1785600 / 2323200 / 1190400 / 2284800 | current freq | read | (b) telemetry | no | optional, for logs |
| policy*/cpuinfo_cur_freq | r-------- root | sysfs_devices_system_cpu | 1075200 / 2323200 / 1920000 / 2284800 | HW current freq | root read only | (b) telemetry | no | no (root only read, low value) |
| policy*/cpuinfo_max_freq | r--r--r-- root | sysfs_devices_system_cpu | 2016000 / 3014400 / 2803200 / 3206400 | HW max | read | (a) ceiling reference | no (rc hardcodes same values in cpu_max_freq) | yes for the cap table, read at runtime instead of hardcoding |
| policy*/cpuinfo_min_freq | r--r--r-- root | sysfs_devices_system_cpu | 364800 / 480000 / 480000 / 480000 | HW min | read | (b) floor reference | no | yes, floor for idle |
| policy*/cpuinfo_transition_latency | r--r--r-- root | sysfs_devices_system_cpu | 0 all | DVFS latency ns | read | no | no | no |
| policy*/affected_cpus, related_cpus | r--r--r-- root | sysfs_devices_system_cpu | p0 "0 1", p2 "2 3 4", p5 "5 6", p7 "7" | cluster membership | read | (a),(b) mapping | no | yes, use to map cpuN to policy instead of hardcoding. |
| policy*/hw_clk_domain | r--r--r-- root | sysfs_devices_system_cpu | 0 / 3 / 1 / 2 | clock domain id | read | no | no | no |
| policy*/scaling_driver | r--r--r-- root | sysfs_devices_system_cpu | qcom-cpufreq-hw | driver | read | no | no | no |
| policy*/scaling_setspeed | rw-r--r-- root | sysfs_devices_system_cpu | <unsupported> | userspace governor setter | unsupported | no | no | no |
| policy7/boost | rw-r--r-- root | sysfs_devices_system_cpu | **1** (enabled) | prime boost frequencies on/off | yes (root) | (b) **disable for idle** (a) | no | **yes, high value**. Prime boost is ON now, exposing 3014400-3206400. A screen-off mode should write 0. |
| /sys/devices/system/cpu/cpufreq/boost | rw-r--r-- root | sysfs_devices_system_cpu | 1 | global cpufreq boost | yes (root) | (a),(b) | no | yes, global switch for idle |
| policy*/stats/time_in_state | r--r--r-- root | sysfs_devices_system_cpu | p0 364800..614400 (99026 ticks at 441600); p2 480000 ... 787200; p5 480000..787200; p7 480000..787200 | per-OPP time | read | (b) verify idle residency | no | optional, for telemetry |
| policy*/stats/total_trans | r--r--r-- root | sysfs_devices_system_cpu | p0 364692; p2 112073; p5 263762; p7 29059 | transitions | read | no | no | optional |
| policy*/stats/reset, trans_table | reset --w-------; trans_table r--r--r-- | sysfs_devices_system_cpu | n/a | stats control | reset only | no | no | no |
| policy*/walt/rtg_boost_freq | rw-r--r-- root | sysfs_devices_system_cpu | p0 614400; p2 787200; p5 787200; p7 0 | RTG boost floor | yes (root) | (b) set to 0 for idle | no | yes, relevant to idle (lowers floor) |
| policy*/walt/hispeed_freq | rw-r--r-- root | sysfs_devices_system_cpu | p0 0, p2 0, p5 0, p7 0 | hispeed step | yes | (b) | no | no (0 = off) |
| policy*/walt/hispeed_load | rw-r--r-- root | sysfs_devices_system_cpu | 90 all | hispeed trigger load % | yes | (b) | no | optional |
| policy*/walt/hispeed_cond_freq | rw-r--r-- root | sysfs_devices_system_cpu | 0 all | conditional hispeed | yes | no | no | no |
| policy*/walt/target_loads | rw-r--r-- root | sysfs_devices_system_cpu | 0 all | target load list | yes | (b) | no | no |
| policy*/walt/boost | rw-r--r-- root | sysfs_devices_system_cpu | 0 all | per-policy boost | yes | (a) | deploy targetresourceconfigs.xml:54 (`cpu0/cpufreq/walt/boost`, cpu0 symlink to policy0) | yes, add per-policy force-off in idle |
| policy*/walt/pl | rw-r--r-- root | sysfs_devices_system_cpu | 0 all | prediction load | yes | (b) | deploy rc:90 (`cpu0/cpufreq/walt/pl`) | no |
| policy*/walt/up_rate_limit_us, down_rate_limit_us | rw-r--r-- root | sysfs_devices_system_cpu | 0 (both, all policies) | rate limit | yes | (b) | deploy rc:91 (`down_rate_limit_us`) | optional, raise up rate for idle |
| policy*/walt/adaptive_low_freq, adaptive_high_freq, adaptive_level_1 | rw-r--r-- root | sysfs_devices_system_cpu | 0 all | adaptive freq thresholds | yes | (a),(b) | deploy targetresourceconfigs.xml:34-35 (`adaptive_low_freq`, `adaptive_high_freq`) | no, unused. |
| policy*/walt/zone_max_util_pct | rw-r--r-- root | sysfs_devices_system_cpu | empty (p0), others | util zone cap | yes | (b) | deploy targetresourceconfigs.xml:37 | no |
| policy*/walt/pl (dup) | | | | | | | | |

### 2. cpuidle (LPM / psci)

Driver and governor (not writable):

| path | mode owner | label | value | controls | writable | relevant | engine | should use? |
|---|---|---|---|---|---|---|---|---|
| /sys/devices/system/cpu/cpuidle/current_driver | r--r--r-- root | sysfs_devices_system_cpu | psci_idle | idle driver | no | (b) | no | no |
| /sys/devices/system/cpu/cpuidle/current_governor | r--r--r-- root | sysfs_devices_system_cpu | qcom-cpu-lpm | idle governor | no (ro) | (b) | no | no |
| /sys/devices/system/cpu/cpuidle/available_governors | r--r--r-- root | sysfs_devices_system_cpu | n/a | list | read | (b) | no | no |
| cpuN/cpuidle/driver/name | r--r--r-- root | sysfs_devices_system_cpu | psci_idle | | read | (b) | no | no |

Per-state (cpu0, cpu2, cpu5, cpu7 representative; the same 3-state layout on all 4). Attrs: name, desc, latency, residency, disable (rw), usage, time, power, above, below, default_status, rejected.

| path | mode owner | label | value | controls | writable | relevant | engine | should use? |
|---|---|---|---|---|---|---|---|---|
| cpu0/cpuidle/state0 | r--r--r-- (name, desc, latency...) | sysfs_devices_system_cpu | WFI, lat 1, res 1, disable 0, usage 1336228, time 938200996 | WFI | read | (b) | no | no, always on |
| cpu0/cpuidle/state1 | disable rw-r--r-- root | sysfs_devices_system_cpu | gold-cluster0-c (pc), lat 1500, res 4011, disable 0, usage 4265 | cluster power collapse (pc) | disable writable | (b) | no | candidate; screen-off could disable to force rail-pc only, but low value (usage low) |
| cpu0/cpuidle/state2 | disable rw-r--r-- root | sysfs_devices_system_cpu | gold-cluster0-c (rail-pc), lat 1600, res 7951, disable 0, usage 15422, time 201217549 | rail-pc deep idle | disable writable | (b) **deep idle** | no | **yes, deep idle candidate**. Lowest power state. Keep enabled for idle; do not disable. |
| cpu2/cpuidle/state1 | rw disable | sysfs_devices_system_cpu | gold-cluster1-c (pc), lat 1500, res 4011 | | yes | (b) | no | candidate |
| cpu2/cpuidle/state2 | rw disable | sysfs_devices_system_cpu | gold-cluster1-c (rail-pc), lat 1600, res 7951, usage 25856 | | yes | (b) | no | **yes, deep idle** |
| cpu5/cpuidle/state1 | rw disable | sysfs_devices_system_cpu | gold-cluster2-c (pc), lat 1500, res 4011 | | yes | (b) | no | candidate |
| cpu5/cpuidle/state2 | rw disable | sysfs_devices_system_cpu | gold-cluster2-c (rail-pc), lat 1600, res 7951, usage 44358 | | yes | (b) | no | **yes, deep idle** |
| cpu7/cpuidle/state1 | rw disable | sysfs_devices_system_cpu | gold-plus-c3 (pc), lat 1650, res 6230, disable 0, usage 95 | | yes | (b) | no | candidate |
| cpu7/cpuidle/state2 | rw disable (mode -rw-r--r--) | sysfs_devices_system_cpu | gold-plus-clust (rail-pc), lat 1850, res 7480, usage 18173 | | yes | (b) | no | **yes, deep idle** (prime cluster is the largest idle win) |

### 3. Core control, hotplug and pause

| path | mode owner | label | value | controls | writable | relevant | engine | should use? |
|---|---|---|---|---|---|---|---|---|
| cpu0..cpu7/online | rw-r--r-- root | sysfs_devices_system_cpu | 1 for all 8 | hotplug | yes (root) | (a) hotplug cap, (b) **core park** | devices.rs:31 (Actuator::Hotplug), 127-130 (`hotplug_cpuN`) | **yes, high value.** Park non-boot CPUs in screen-off. Engine already has the actuator. |
| /sys/devices/system/cpu/present | r | sysfs_devices_system_cpu | 0-7 | present CPUs | read | (a) cpu_count | devices.rs:~415-419 (`cpu_count`) | yes |
| /sys/devices/system/cpu/hotplug/states | r--r--r-- root | sysfs_devices_system_cpu | long list of states (dump only) | hotplug state machine | read | no | no | no |
| cpu0/core_ctl (and cpu2, cpu5, cpu7) | dir | | | core_ctl per cluster | | | | |
| core_ctl/enable | rw-r--r-- root (cpu0,2,5); cpu7 rw-r--r-- root | sysfs_devices_system_cpu | cpu0 0, cpu2 0, cpu5 1, cpu7 1 | enable core_ctl | yes | (a),(b) | deploy targetresourceconfigs.xml:85-86 (`not_preferred`, `offline_delay_ms` on cpu0 only) | **yes**. Enabling core_ctl with max_cpus is the simplest cluster park. Note cpu2 core_ctl disabled while cpu5 and cpu7 are enabled. |
| core_ctl/min_cpus | rw-r--r-- root | sysfs_devices_system_cpu | cpu0 2, cpu2 3, cpu5 0, cpu7 0 | cluster floor | yes | (b) | no | yes, set to 0 for screen-off cluster park. |
| core_ctl/max_cpus | rw-r--r-- root (cpu0); rw-rw-r-- (cpu7) | sysfs_devices_system_cpu | cpu0 2, cpu2 3, cpu5 2, cpu7 1 | cluster ceiling | yes | (a),(b) | no | **yes, high value**. cpu7 max_cpus=1 already caps prime. Lower cpu5 to 1 and cpu2 to 1 for idle. |
| core_ctl/busy_up_thres, busy_down_thres | rw-r--r-- root (cpu0,2,5); rw-rw-r-- (cpu7) | sysfs_devices_system_cpu | cpu0 "0 0"; cpu2 "60 60 60"/"30 30 30"; cpu5 "60 60"/"30 30"; cpu7 "90"/"30" | busy thresholds | yes | (b) | no | optional |
| core_ctl/offline_delay_ms | rw-r--r-- root | sysfs_devices_system_cpu | 100 on all | hysteresis before offline | yes | (b) | deploy targetresourceconfigs.xml:86 (`offline_delay_ms` on cpu0) | optional, lower for responsiveness |
| core_ctl/not_preferred | rw-r--r-- root | sysfs_devices_system_cpu | cpu0 "0 0"; cpu5 "1 1"; cpu7 "1" | CPUs core_ctl avoids | yes | (b) | deploy targetresourceconfigs.xml:85 (`not_preferred` on cpu0) | yes, set prime not_preferred in idle |
| core_ctl/active_cpus, need_cpus, global_state | r--r--r-- root | sysfs_devices_system_cpu | cpu0 active 2 need 2; cpu2 active 3; cpu5 active 0; cpu7 active 1 | live state | read | (b) telemetry | no | yes, use to verify park worked |
| core_ctl/min_partial_cpus, task_thres, nrrun_cpu_mask, nrrun_cpu_misfit_mask, assist_cpu_mask, assist_cpu_misfit_mask, assist_cpu_min_misfit, nrrun_cpu_min_misfit | rw / r | sysfs_devices_system_cpu | see per-cpu dumps | misfit and assist masks | mixed | (b) | no | no, keep default |
| core_ctl/enable on cpu0 | rw-r--r-- root | sysfs_devices_system_cpu | 0 | | yes | | | |
| /sys/kernel/msm_performance/parameters/cpu_max_freq | r--r--r-- root (locked by rc) | vendor_sysfs_msm_perf | 0:2016000 1:2016000 2:3014400 3:3014400 4:3014400 5:2803200 6:2803200 7:3206400 | msm_perf cluster max | **no** (rc sets 0444) | (a) | deploy rc:18-20 (write hardware max then lock); deploy targetresourceconfigs.xml:33 | no. Rc locks it so only the engine's cpu_limits applies. Keep. |
| /sys/kernel/msm_performance/parameters/cpu_min_freq | rw-r--r-- root | vendor_sysfs_msm_perf | 0:364800 1:364800 2:480000 ... 7:480000 | touch/launch floor | yes | (b) floor | deploy targetresourceconfigs.xml:32 | no. Rc says leave alone. |
| /sys/kernel/msm_performance/parameters/core_ctl_register | rw-r--r-- root | vendor_sysfs_msm_perf | N | core_ctl registration | yes | no | no | no |
| /sys/kernel/msm_performance/parameters/evnt_gplaf_pid | rw-r--r-- root | vendor_sysfs_msm_perf | 0 | event pid | yes | no | no | no |
| /sys/kernel/msm_performance/parameters/inst | r--r--r-- root | vendor_sysfs_msm_perf | 600718032396:158:4224319498142:89 | counters | read | no | no | no |
| /sys/class/thermal/thermal_message/cpu_limits | rw-rw-r-- root | sysfs_thermal | exists (empty at capture) | engine's CPU cap channel `cpuN <kHz>` | yes (root) | (a) primary | devices.rs:15 (CPU_LIMITS), 29, 113 | yes, already the preferred actuator |
| /sys/class/thermal/thermal_message/boost | rw-rw-rw- root | sysfs_thermal | | boost channel | yes | (a) | boost.rs:12,91,169; lib.rs:169 | yes, already used |

### 4. Cooling devices (CPU-related)

Mode for all `/sys/class/thermal/cooling_device*/cur_state`: rw-r--r-- root, label `sysfs_thermal`. `type`, `max_state` read-only.

| device | type | cur | max | relevant | engine mapping | should use? |
|---|---|---|---|---|---|---|
| cooling_device0 | cpu-hotplug2 | 0 | 1 | (a) | no (devices.rs:404-ish `_ => return None`) | no, use `online` instead |
| cooling_device1 | cpu-hotplug0 | 0 | 1 | (a) | no | no, use online |
| cooling_device2 | cpu-hotplug1 | 0 | 1 | (a) | no | no |
| cooling_device3 | cpu-hotplug6 | 0 | 1 | (a) | no | no |
| cooling_device4 | cpu-hotplug4 | 0 | 1 | (a) | no | no |
| cooling_device5 | cpu-hotplug3 | 0 | 1 | (a) | no | no |
| cooling_device6 | cpu-hotplug5 | 0 | 1 | (a) | no | no |
| cooling_device7 | cpu-hotplug7 | 0 | 1 | (a) | no | no |
| cooling_device8 | pause-cpu0 | 0 | 1 | (a) | no mapping (digit rule only covers cpu-isolate, cpufreq-cpu, thermal-cpufreq-) | yes, map to Cpu for AIDL |
| cooling_device9 | pause-cpu1 | 0 | 1 | (a) | no | yes |
| cooling_device12 | pause-cpu2 | 0 | 1 | (a) | no | yes |
| cooling_device15 | pause-cpu3 | 0 | 1 | (a) | no | yes |
| cooling_device17 | pause-cpu4 | 0 | 1 | (a) | no | yes |
| cooling_device19 | pause-cpu5 | 0 | 1 | (a) | no | yes |
| cooling_device21 | pause-cpu6 | 0 | 1 | (a) | no | yes |
| cooling_device22 | pause-cpu7 | 0 | 1 | (a) | no | yes |
| cooling_device10,11,14,16,18,20,23,24,25 | thermal-pause-1,2,4,8,10,20,C0,80,40 | 0 | 1 | (a) | devices.rs:405-406 mapped to Cpu | yes (mapped) |
| cooling_device13 | thermal-pause-3C | 0 | 1 | (a) | no (not in list; `3C` is not a single digit) | yes, add if it is a real cluster pause |
| cooling_device26 | cpufreq-cpu0 | 0 | 14 | (a) | devices.rs:409 (digit rule, mapped) | yes |
| cooling_device27 | cpufreq-cpu2 | 0 | 22 | (a) | devices.rs:409 | yes |
| cooling_device28 | cpufreq-cpu5 | 0 | 20 | (a) | devices.rs:409 | yes |
| cooling_device29 | cpufreq-cpu7 | 0 | 22 | (a) | devices.rs:409 | yes |
| cooling_device31 | cpu-cluster0 | 0 | 14 | (a) | no in aidl_cooling_type (boost.rs:120 uses `cpu-cluster{c}` as device name) | yes, map to Cpu |
| cooling_device32 | cpu-cluster1 | 0 | 22 | (a) | no | yes |
| cooling_device33 | cpu-cluster2 | 0 | 20 | (a) | no | yes |
| cooling_device34 | cpu-cluster3 | **3** | 22 | (a) | no | yes. Currently cur_state=3 (active cap on prime). |
| cooling_device35 | display-fps | 0 | 16 | no | devices.rs `display-fps` | no |
| cooling_device39 | gpu | 5 | 10 | no | devices.rs gpu | no |
| cooling_device37 | kgsl | 0 | 10 | no | no | no |
| cooling_device38 | panel0-backlight | 255 | 255 | (b) | no | no |

Note: the engine maps `thermal-cluster-3-7` and `thermal-cluster-4-7` to Cpu (devices.rs:407). Neither type exists on this phone. The actual cluster types are `cpu-cluster0..3`.

### 5. /proc/sys/walt (sched knobs)

Values as read. Writable = `rw` mode; `r` = read only. All are `proc:s0` label.

| knob | mode | value | relevance | engine | should use? |
|---|---|---|---|---|---|
| sched_boost | rw-r--r-- | 0 | (a),(b) global boost | deploy targetresourceconfigs.xml:38 (0x3/0x0) | yes, force 0 in idle |
| sched_user_hint | rw | 0 | (b) | targetresourceconfigs.xml:61 | optional |
| sched_per_task_boost | rw | 1 0 | (a) | targetresourceconfigs.xml:60 | no |
| sched_per_task_boost_period_ms | rw | 1 0 | (a) | no | no |
| sched_min_task_util_for_boost | rw | 51 | (a) | targetresourceconfigs.xml:59 | no |
| sched_min_task_util_for_colocation | rw | 35 | (a) | targetresourceconfigs.xml:58 | no |
| sched_min_task_util_for_uclamp | rw | 51 | (a) | no | no |
| sched_busy_hyst_ns | rw | 0 | (b) busy hysteresis | targetresourceconfigs.xml:30 | yes, set in idle to shrink or tune |
| sched_busy_hysteresis_enable_cpus | rw | 0 | (b) | targetresourceconfigs.xml:57 | optional |
| sched_coloc_busy_hysteresis_enable_cpus | rw | 248 | (b) | targetresourceconfigs.xml:64 | optional |
| sched_coloc_busy_hyst_cpu_ns | rw | 16000000 x7, 5000000 | (b) | no | optional |
| sched_coloc_busy_hyst_max_ms | rw | 5000 | (b) | no | no |
| sched_coloc_busy_hyst_cpu_busy_pct | rw | 10 x7, 95 | (b) | no | no |
| sched_coloc_downmigrate_ns | rw | 400000000 | (b) | targetresourceconfigs.xml:63 | no |
| sched_hyst_min_coloc_ns | rw | 80000000 | (b) | no | no |
| sched_util_busy_hyst_cpu_ns | rw | 8500000 x7, 2000000 | (b) | no | no |
| sched_util_busy_hyst_cpu_util | rw | 1 x7, 15 | (b) | no | no |
| sched_util_busy_hysteresis_enable_cpus | rw | 255 | (b) | no | no |
| sched_ravg_window_nr_ticks | rw | 2 | (b) | targetresourceconfigs.xml:69 | no |
| sched_window_stats_policy | rw | 2 | (b) | targetresourceconfigs.xml:66 | no |
| sched_sync_hint_enable | rw | 1 | (b) | targetresourceconfigs.xml:68 | no |
| sched_wake_up_idle | rw | 1 0 | (b) | targetresourceconfigs.xml:81 | yes, reduces wake placements |
| sched_low_latency | rw | 1 0 | (b) | targetresourceconfigs.xml:75 | no |
| sched_force_lb_enable | rw | 1 | (b) | targetresourceconfigs.xml:74 | no |
| sched_force_frequent_yielder | rw | 0 | (b) | no | no |
| sched_skip_sp_newly_idle_lb | rw | 1 | (b) | no | no |
| sched_asymcap_boost | rw | 0 | (a) | no | no |
| sched_auto_penalty | rw | 0 | (a) | no | no |
| sched_disable_minfreq_pause | rw-rw-r-- | 0 | (a) thermal-pause on min freq | no | no |
| sched_disable_mvp_thres | rw | 60000 | (b) | no | no |
| sched_downmigrate | rw | 40 60 60 | (b) | no | no |
| sched_upmigrate | rw | 70 85 85 | (b) | no | no |
| sched_early_downmigrate | rw | 1295 1204 1204 | (b) | no | no |
| sched_early_upmigrate | rw | 1150 1077 1077 | (b) | no | no |
| sched_group_upmigrate, sched_group_downmigrate | rw | 90 / 80 | (b) | targetresourceconfigs.xml:49-50 Supported="no" | no |
| sched_cluster_util_thres_pct | rw | 40 | (b) | no | no |
| sched_idle_enough | rw | 30 (all) | (b) | no | no |
| sched_heavy_nr | rw | 0 | (b) | no | no |
| sched_high_perf_cluster_freq_cap | rw | 2147483647 x4 | (a) no cap | no | no |
| sched_max_freq_partial_halt | rw | 1190400 | (a) | no | no |
| sched_disable_mvp_thres | rw | 60000 | (b) | no | no |
| sched_em_inflate_pct | rw | 100 | (b) | no | no |
| sched_em_inflate_thres | rw | 1024 | (b) | no | no |
| sched_enable_tp | rw | 0 | (b) | no | no |
| sched_pipeline | rw | 1 0 | (a) pipeline | no | no |
| sched_pipeline_cpus | rw | 152 | | no | no |
| sched_pipeline_busy_boost_pct | rw | 0 | | no | no |
| sched_pipeline_* (other 10 knobs) | rw | various | | no | no |
| sched_sbt_enable | rw | 1 | (b) | no | no |
| sched_sbt_pause_cpus | rw | 96 | (a) pause | no | no |
| sched_sbt_delay_windows | rw | 0 | | no | no |
| sched_walt_core_util | rw | 345 320 104 118 139 127 98 96 | (b) | no | no |
| sched_walt_rotate_big_tasks | rw | 1 | | no | no |
| sched_suppress_region2 | rw | 1 | | no | no |
| sched_storage_boost_disable | rw | 0 | (b) | no | no |
| sched_many_wakeup_threshold | rw | 1000 | (b) | targetresourceconfigs.xml:67 | no |
| sched_task_read_pid | rw | 1 | | no | no |
| sched_task_unfilter_period | rw | 100000000 | | no | no |
| sched_user_hint | rw | 0 | | | |
| sched_lib_mask_force | rw | 252 | | no | no |
| sched_lib_name | rw | libunity.so, libfb.so | | no | no |
| sched_lib_task | rw | UnityMain | | no | no |
| sched_init_task_load | rw | 1 0 | | targetresourceconfigs.xml:41 (Supported=no) | no |
| sched_long_running_rt_task_ms | rw | 0 | | no | no |
| sched_lrpb_active_ms | rw | 7 11 15 | | no | no |
| sched_ed_boost | rw | 10 | | no | no |
| sched_idle_enough_clust | rw | 30 x4 | (b) | no | no |
| sched_cluster_util_thres_pct_clust | rw | 40 x4 | (b) | no | no |
| sched_conservative_pl | rw | 0 | | no | no |
| sched_pipeline_* / sched_pipeline_pin_thres_* | rw | 60 / 50 | | no | no |
| sched_single_thread_pipeline | rw | 0 | | no | no |
| sched_sibling_cluster | rw | -1 x4 | | no | no |
| sched_group_id | rw | 1 0 | | no | no |
| sched_many_wakeup_threshold | rw | 1000 | | targetresourceconfigs.xml:67 | no |
| sched_storage_boost_disable | rw | 0 | | no | no |
| sched_busy_hyst_ns | rw | 0 | | targetresourceconfigs.xml:30 | yes |
| sched_sync_hint_enable | rw | 1 | | targetresourceconfigs.xml:68 | no |
| sched_task_read_pid | rw | 1 | | no | no |
| sched_per_task_boost_period_ms | rw | 1 0 | | no | no |
| sched_upmigrate / sched_downmigrate (dup) | | | | | |
| panic_on_walt_bug | rw-r--r-- | 1162141211 | | no | no |
| sys_miui_power_enhance | rw | 0 | | no | no |
| task_load_boost | rw | 1 0 | | no | no |
| task_reduce_affinity | rw | 1 -1 | | no | no |
| walt_low_latency_task_threshold | rw | 325 | | targetresourceconfigs.xml:77 | no |
| walt_rtg_cfs_boost_prio | rw | 99 | | targetresourceconfigs.xml:73 | no |
| mpam_part_id | r--r--r-- | 1 0 | | no | no |
| input_boost/input_boost_freq | rw-r--r-- proc_slide_enable | 614400 0 0 0 0 0 0 0 | (a) | targetresourceconfigs.xml:154 | no |
| input_boost/input_boost_ms | rw | 40 | (b) | no | no |
| input_boost/powerkey_input_boost_freq | rw | 1785600 0 2611200 0 0 2611200 0 2515200 | (b) | no | no |
| input_boost/powerkey_input_boost_ms | rw | 400 | (b) | no | no |
| input_boost/powerkey_sched_boost_on_input | rw | 1 | (b) | no | yes, keep 0 or force 0 in idle |
| input_boost/sched_boost_on_input | rw | 0 | (b) | no | no |
| input_boost/volkey_* | rw | 40 / 1 | (b) | no | no |
| cluster0..cluster3/smart_freq, cluster*/ (dirs) | dr-xr-xr-x | | | no | no |

(The walt sched_* list is long; the rows above cover every name read. Knobs not re-read individually are noted as "(dup)" or grouped.)

### Engine coverage summary

- Used by engine: `thermal_message/cpu_limits` (devices.rs:15,29,113), `online` and `hotplug_cpuN` (devices.rs:31,127-130), `scaling_max_freq` fallback (devices.rs:113,118-119), `scaling_available_frequencies` and `scaling_boost_frequencies` (devices.rs:426-430), `cpuN/cpufreq` symlink (devices.rs:112), cooling-device mapping for `pause-cpu*`-style names (devices.rs:405-409), `thermal_message/boost` (boost.rs:12,91,169; lib.rs:169).
- Used by rc/deploy only: msm_performance `cpu_max_freq` (rc:18-20 and cil), `cpu_min_freq` (targetresourceconfigs.xml:32), core_ctl `not_preferred` and `offline_delay_ms` on cpu0 (targetresourceconfigs.xml:85-86), most walt knobs (targetresourceconfigs.xml:30-82).
- Not used by engine and no reference: all `cpuidle/*`, `core_ctl/enable|min_cpus|max_cpus` (except cpu0 not_preferred), `policy*/boost`, `cpufreq/boost`, `stats/*`, `input_boost/*`, most `sched_*`.

Gaps found:
1. `cpu-cluster0..3` cooling types are not mapped in `aidl_cooling_type` (devices.rs:~402-416); only `thermal-cluster-3-7`/`4-7` are, and those types do not exist on this phone.
2. `pause-cpuN` (N = 0-7 subset) are not mapped; only `cpufreq-cpuN`, `cpu-isolate`, and `thermal-pause-*` are.
3. `policy7/boost` = 1 with boost frequencies 3014400-3206400 is live on prime. Engine does not touch it.
4. `cpuidle` disable is never written; deep idle (state2 rail-pc) is untouched.

### Screen-off idle: top 5 nodes

1. `/sys/devices/system/cpu/cpu{0..7}/online` (rw-r--r-- root, sysfs_devices_system_cpu). Current 1 on all. Engine already has the actuator (devices.rs:31,127-130). Best for parking CPUs. Label: `u:object_r:sysfs_devices_system_cpu:s0`.
2. `/sys/devices/system/cpu/cpu7/core_ctl/max_cpus` (rw-rw-r-- root, sysfs_devices_system_cpu). Current 1, `enable=1`, `not_preferred=1`. Caps prime to one CPU. Engine does not use it. Label: `u:object_r:sysfs_devices_system_cpu:s0`.
3. `/sys/devices/system/cpu/cpufreq/policy7/boost` (rw-r--r-- root, sysfs_devices_system_cpu). Current 1, so prime boost (3014400-3206400) is live. Writing 0 removes boost for idle. Label: `u:object_r:sysfs_devices_system_cpu:s0`.
4. `/sys/devices/system/cpu/cpu{2,5,7}/cpuidle/state2/disable` (rw-r--r-- root, sysfs_devices_system_cpu). Current disable 0, rail-pc deep idle heavily used. Keep enabled for idle, so this is a candidate for no change, not a write. Label: `u:object_r:sysfs_devices_system_cpu:s0`.
5. `/sys/class/thermal/thermal_message/cpu_limits` (rw-rw-r-- root, sysfs_thermal). Engine's preferred cap channel (devices.rs:15). Label: `u:object_r:sysfs_thermal:s0`. Clusters are still capped via `policy*/scaling_max_freq` if this is absent, so this is the cleanest single path for lowering caps.

Honorable: `/proc/sys/walt/sched_boost` (rw, 0, label proc:s0), `/sys/devices/system/cpu/cpufreq/policy*/walt/rtg_boost_freq`, `/proc/sys/walt/input_boost/powerkey_sched_boost_on_input`.

Counts: about 330 distinct nodes read (134 cpufreq, 23+ cpuidle, 11 cpu-core/hotplug, 50+ core_ctl, 5 msm_performance, 85+ walt/sched, ~70 cooling devices with CPU rows counted). Some repetitive rows are grouped per the policy/cpu pattern above.

---

## K-16: GPU (kgsl / devfreq) and memory bus (bus_dcvs) inventory

Device: POCO F7 (SM8735), adb serial 6fdc2e3a, read-only (cat/ls/readlink only). Values captured live at 2026-12-19 session time.

Legend:
- Mode/owner/label: `ls -lZ` output. Labels: `vendor_sysfs_kgsl` (kgsl and devfreq), `sysfs_devices_system_cpu` (bus_dcvs), `sysfs_memory` (DDR cur_freq), `sysfs_thermal` (cooling devices), `vendor_sysfs_kgsl_gpuclk` (gpuclk), `vendor_sysfs_kgsl_gpu_model` (gpu_model), `vendor_sysfs_kgsl_shell` (perfcounter).
- Relevance: (a) = thermal cap, (b) = screen-off idle mode.
- Engine usage is from a grep of `C:\Users\Nischay_12089\Desktop\thermalengine\Nish-thermalizer\crates\` and `...\deploy\`.

### 1. Key facts (read first)

- GPU thermal cap is already at 510 MHz on this device at read time: `max_gpuclk`=510000000, `max_clock_mhz`=510, devfreq `max_freq`=510000000, `thermal_pwrlevel`=8 (pwrlevel 8 = 510 MHz). `max_pwrlevel`=0 (1150 MHz) and `min_pwrlevel`=10 (264 MHz). Whoever set the 510 cap (stock thermal HAL or the engine) is not known from these reads.
- GPU OPP table: 1150, 1100, 1050, 937, 873, 763, 688, 644, 510, 362, 264 MHz (pwrlevel 0 to 10).
- Screen-off idle: GPU at 264 MHz, devfreq `cur_freq`=264000000, `gpu_busy_percentage`=2, `gpu_load`=6. `idle_timer`=80 (ms).
- `kgsl` cooling device (cdev 37) cur_state 0 of 10; `gpu` cooling device (cdev 39) cur_state 5 of 10. The cur_state-to-MHz mapping for cdev 39 is not verified here.
- DDR and LLCC bwmon `min_freq` = 547000 and 350000 kHz; both are at floor (cur_freq equals min). L3 cur is 1497600 kHz, so L3 is not idle.
- DDRQOS group is a disabled stub on this device: `hw_max_freq`=1, `available_frequencies`="0 1". No real DDRQOS scaling.
- Deploy config references `bwmon-llcc-prime` and `bwmon-llcc-gold`, which do NOT exist on this device (only `240b7400.qcom,bwmon-llcc` exists). Those opcodes are dead on this SoC.
- Engine (Rust) has zero references to bus_dcvs, memlat, bwmon or llcc. Only the deploy XML (QTI perf config) touches them.

### 2. kgsl-3d0 (/sys/class/kgsl/kgsl-3d0/)

| path | mode owner label | value | controls | relevant | engine usage |
|---|---|---|---|---|---|
| max_gpuclk | -rw-r--r-- root vendor_sysfs_kgsl | 510000000 | GPU max clock Hz (hard cap) | (a) cap. Writable by root. | no direct use. Cap is via cooling cdev 39 (devices.rs:98). should use? yes, as the GPU cap write path, or keep cdev. Pick one. |
| max_clock_mhz | -rw-r--r-- root vendor_sysfs_kgsl | 510 | GPU max MHz (read-side) | (a) | no. should use? read-only check. |
| min_clock_mhz | -r--r--r-- root vendor_sysfs_kgsl | 264 | GPU min MHz | (b) floor | no. should use? read only. |
| max_pwrlevel | -rw-rw-r-- root vendor_sysfs_kgsl | 0 | highest allowed pwrlevel index | (a) | no. should use? alternative cap (index 8 = 510 MHz). |
| min_pwrlevel | -rw-rw-r-- system system vendor_sysfs_kgsl | 10 | lowest allowed pwrlevel (264 MHz) | (b) idle floor, already minimal | no. should use? leave at 10. |
| default_pwrlevel | -rw-r--r-- root vendor_sysfs_kgsl | 10 | power level on boot | (b) | no. should use? no. |
| thermal_pwrlevel | -rw-r--r-- root vendor_sysfs_kgsl | 8 | level forced by thermal (510 MHz) | (a) | no. should use? read to confirm cap state. |
| num_pwrlevels | -r--r--r-- root vendor_sysfs_kgsl | 11 | count of pwrlevels | (a) | no. |
| freq_table_mhz | -r--r--r-- root vendor_sysfs_kgsl | 1150 1100 1050 937 873 763 688 644 510 362 264 | OPP table MHz | (a) | no. should use? yes, to map cap index. |
| gpu_available_frequencies | -rw-rw-r-- root vendor_sysfs_kgsl | 1150000000 ... 264000000 | OPP table Hz | (a) | no. should use? yes, as the source of OPP values. |
| gpuclk | -rw-r--r-- root vendor_sysfs_kgsl_gpuclk | 264000000 | current GPU clock Hz | (b) | no. |
| clock_mhz | -r--r--r-- root vendor_sysfs_kgsl | 264 | current GPU MHz | (b) | no. |
| gpu_busy_percentage | -r--r--r-- root vendor_sysfs_kgsl | 2 | GPU busy % | (b) idle signal | no. should use? yes, idle-detect input. |
| gpubusy | -r--r--r-- root vendor_sysfs_kgsl | 0 0 | raw busy counters | (b) | no. should use? alternative busy signal. |
| gpu_clock_stats | -r--r--r-- root vendor_sysfs_kgsl | 0 0 0 0 0 0 218092 757053 40944474 13670224 61407458 | time-in-state per OPP | (b) telemetry | no. |
| idle_timer | -rw-rw-r-- root vendor_sysfs_kgsl | 80 | ms before GPU idle/nap | (b) key knob | no. should use? yes, screen-off could shorten it. |
| force_clk_on | -rw-rw-r-- root vendor_sysfs_kgsl | 0 | forces clocks on | (b) keep 0 | no. should use? never write 1 in idle. |
| force_bus_on | -rw-rw-r-- root vendor_sysfs_kgsl | 0 | forces bus vote | (b) keep 0 | no. |
| force_rail_on | -rw-rw-r-- root vendor_sysfs_kgsl | 0 | forces rail on | (b) keep 0 | no. |
| force_no_nap | -r--r--r-- root vendor_sysfs_kgsl | 0 | disables nap | (b) | no. |
| ifpc | -r--r--r-- root vendor_sysfs_kgsl | 1 | inter-frame power collapse on | (b) keep on | no. |
| ifpc_count | -r--r--r-- root vendor_sysfs_kgsl | 0x12BEFA3 | IFPC entry count | (b) telemetry | no. |
| bus_split | -rw-r--r-- root vendor_sysfs_kgsl | 1 | split GPU bus voting | (b) | no. |
| rt_bus_hint | -r--r--r-- root vendor_sysfs_kgsl | 0x0 | RT bus hint | (b) | no. |
| minbw_timer | -rw-r--r-- root vendor_sysfs_kgsl | 0 | min bandwidth hold timer | (b) | no. |
| l3_vote | -rw-r--r-- root vendor_sysfs_kgsl | 1 | GPU votes L3 | (b) | no. should use? keep. |
| gpu_llc_slice_enable | -rw-r--r-- root vendor_sysfs_kgsl | 1 | LLC slice for GPU | (b) | no. |
| gpuhtw_llc_slice_enable | -rw-r--r-- root vendor_sysfs_kgsl | 1 | LLC slice for GPU HTW | (b) | no. |
| throttling | -rw-r--r-- root vendor_sysfs_kgsl | 0 | throttle state | (a) | no. should use? read. |
| thermal_time | -r--r--r-- root vendor_sysfs_kgsl | 0 | time in thermal throttle | (a) | no. |
| temp | -r--r--r-- root vendor_sysfs_kgsl | 36400 | GPU temp mC | (a) | no. should use? cross-check with gpu-N zones (devices.rs:17). |
| popp | -r--r--r-- root vendor_sysfs_kgsl | 0 | POPP (adaptive power) | (a) | no. |
| dcvs_tuning_mingap | -r--r--r-- root vendor_sysfs_kgsl | 0x0 | DCVS tuning | (b) | no. |
| dcvs_tuning_numbusy | -r--r--r-- root vendor_sysfs_kgsl | 0x0 | DCVS tuning | (b) | no. |
| dcvs_tuning_penalty | -r--r--r-- root vendor_sysfs_kgsl | 0x0 | DCVS tuning | (b) | no. |
| acd | -rw-r--r-- root vendor_sysfs_kgsl | 1 | adaptive clock distribution | (b) | no. |
| bcl | -rw-r--r-- root vendor_sysfs_kgsl | 1 | battery current limit | (a) | no. |
| clx | -rw-r--r-- root vendor_sysfs_kgsl | 0 | CLX | (a) | no. |
| dms | -rw-r--r-- root vendor_sysfs_kgsl | 0 | dynamic memory scale | (b) | no. |
| gmu_ab | -rw-r--r-- root vendor_sysfs_kgsl | 1 | GMU AB vote | (b) | no. |
| lm | -rw-r--r-- root vendor_sysfs_kgsl | 0 | limits management | (a) | no. |
| lpac | -r--r--r-- root vendor_sysfs_kgsl | 1 | LPAC queue | (b) | no. |
| hwcg | -r--r--r-- root vendor_sysfs_kgsl | 1 | hardware clock gating | (b) | no. |
| preemption | -rw-r--r-- root vendor_sysfs_kgsl | 1 | preemption | (b) | no. |
| preempt_count | -r--r--r-- root vendor_sysfs_kgsl | 0x6D71 | preempt count | telemetry | no. |
| pwrscale | -rw-r--r-- root vendor_sysfs_kgsl | 1 | devfreq governor enable | (a) | no. |
| sptp_pc | -rw-r--r-- root vendor_sysfs_kgsl | 0 | SP/TP power collapse | (b) | no. |
| wake_timeout | -rw-r--r-- root vendor_sysfs_kgsl | 100 | wake timeout | (b) | no. |
| wake_nice | -rw-r--r-- root vendor_sysfs_kgsl | -7 | wake nice | (b) | no. |
| touch_wake | -rw-r--r-- root vendor_sysfs_kgsl | 0 | touch wake | (b) | no. |
| reset_count | -r--r--r-- root vendor_sysfs_kgsl | 3668 | GPU resets | telemetry | no. |
| ft_policy | -rw-r--r-- root vendor_sysfs_kgsl | 0xC2 | fault tolerance | not relevant | no. |
| ft_long_ib_detect | -rw-r--r-- root vendor_sysfs_kgsl | 1 | long IB detect | not relevant | no. |
| ft_hang_intr_status | -r--r--r-- root vendor_sysfs_kgsl | 1 | hang intr | not relevant | no. |
| ft_pagefault_policy | -rw-r--r-- root vendor_sysfs_kgsl | 0x0 | pagefault policy | not relevant | no. |
| gpufaults | -r--r--r-- root vendor_sysfs_kgsl | 0 0 0 0 0 0 0 0 | fault counts | telemetry | no. |
| pagefaults | -r--r--r-- root vendor_sysfs_kgsl | 0 (all) | pagefault counts | telemetry | no. |
| gpufault_procs | -r--r--r-- root vendor_sysfs_kgsl | (empty) | faulting procs | telemetry | no. |
| pagefault_procs | -r--r--r-- root vendor_sysfs_kgsl | (not captured) | faulting procs | telemetry | no. |
| gpu_model | -r--r--r-- root vendor_sysfs_kgsl_gpu_model | Adreno825 | GPU model | identity | no. should use? identity only. |
| dev | -r--r--r-- root vendor_sysfs_kgsl | 455:0 | char dev major:minor | identity | no. |
| perfcounter | -rw-rw--w- root shell vendor_sysfs_kgsl_shell | (write-only) | perf counter select | not relevant | no. Do not touch. |
| snapshot/ | dir | dump, faultcount, force_panic | crash snapshot | not relevant | no. Do NOT write force_panic. |
| power/control | -rw-r--r-- root vendor_sysfs_kgsl | auto | runtime PM control | (b) | no. |
| power/autosuspend_delay_ms | -rw-r--r-- root vendor_sysfs_kgsl | I/O error | runtime PM delay | (b) | no. |
| power/runtime_status | -r--r--r-- root vendor_sysfs_kgsl | unsupported | runtime PM | (b) | no. |

Other kgsl nodes (listed, not read): `uevent`, `subsystem`, `device`, `devfreq` symlink.

### 3. devfreq (/sys/class/devfreq/)

| path | mode owner label | value | controls | relevant | engine usage |
|---|---|---|---|---|---|
| 3d00000.qcom,kgsl-3d0/governor | -rw-r--r-- root vendor_sysfs_kgsl | msm-adreno-tz | GPU devfreq governor | (a)(b) | no. |
| 3d00000.qcom,kgsl-3d0/min_freq | -rw-rw-r-- root vendor_sysfs_kgsl | 264000000 | devfreq floor | (b) | no. should use? floor, leave. |
| 3d00000.qcom,kgsl-3d0/max_freq | -rw-r--r-- root vendor_sysfs_kgsl | 510000000 | devfreq ceiling (cap) | (a) cap | no. should use? yes, a clean cap for screen-off (match max_gpuclk). |
| 3d00000.qcom,kgsl-3d0/cur_freq | -r--r--r-- root vendor_sysfs_kgsl | 264000000 | current GPU Hz | (b) | no. |
| 3d00000.qcom,kgsl-3d0/target_freq | -r--r--r-- root vendor_sysfs_kgsl | 264000000 | target Hz | (b) | no. |
| 3d00000.qcom,kgsl-3d0/available_frequencies | -r--r--r-- root vendor_sysfs_kgsl | 11 OPPs | OPP list | (a) | no. |
| 3d00000.qcom,kgsl-3d0/available_governors | -r--r--r-- root vendor_sysfs_kgsl | msm-adreno-tz | governors | (a) | no. |
| 3d00000.qcom,kgsl-3d0/gpu_load | -r--r--r-- root vendor_sysfs_kgsl | 6 | GPU load % | (b) idle signal | no. should use? yes. |
| 3d00000.qcom,kgsl-3d0/mod_percent | -rw-r--r-- root vendor_sysfs_kgsl | 100 | load modulation % | (b) | no. |
| 3d00000.qcom,kgsl-3d0/name | -r--r--r-- root vendor_sysfs_kgsl | 3d00000.qcom,kgsl-3d0 | device name | identity | no (engine matches the name string, see section 6). |
| kgsl-busmon/governor | -rw-r--r-- root vendor_sysfs_kgsl | gpubw_mon | GPU bus monitor governor | (b) | no. |
| kgsl-busmon/min_freq | -rw-rw-r-- root vendor_sysfs_kgsl | 264000000 | GPU BW floor | (b) | no. |
| kgsl-busmon/max_freq | -rw-r--r-- root vendor_sysfs_kgsl | 1150000000 | GPU BW ceiling | (a) BW cap | no. should use? maybe, lower BW cap for screen-off. |
| kgsl-busmon/cur_freq | -r--r--r-- root vendor_sysfs_kgsl | 0 | current BW (Hz read as 0) | (b) | no. |
| kgsl-busmon/target_freq | -r--r--r-- root vendor_sysfs_kgsl | 264000000 | target BW | (b) | no. |
| kgsl-busmon/available_frequencies | -r--r--r-- root vendor_sysfs_kgsl | 11 OPPs | BW OPPs | (a) | no. |
| kgsl-busmon/name | -r--r--r-- root vendor_sysfs_kgsl | kgsl-busmon | name | identity | no. |

The kgsl-busmon directory has no `gpu_load` or `mod_percent` file.

### 4. bus_dcvs group nodes (/sys/devices/system/cpu/bus_dcvs/)

Group-level files on DDR, L3 and LLCC use the same mode pattern: available_frequencies (r--r--r--), boost_freq (rw-rw-r--), cur_freq (r--r--r--), hw_max_freq (r--r--r--), hw_min_freq (r--r--r--). DDR `cur_freq` label is `sysfs_memory`; the others are `sysfs_devices_system_cpu`.

| path | mode owner label | value | controls | relevant | engine usage |
|---|---|---|---|---|---|
| DDR/hw_min_freq | r--r--r-- root sysfs_devices_system_cpu | 547000 kHz | DDR hardware floor | (b) | no (no `DDR` / `bus_dcvs` string in crates). |
| DDR/hw_max_freq | r--r--r-- root sysfs_devices_system_cpu | 4761600 kHz | DDR hardware ceiling | (a) | no. |
| DDR/cur_freq | r--r--r-- root sysfs_memory | 547000 kHz | DDR current | (b) | no. |
| DDR/boost_freq | rw-rw-r-- root sysfs_devices_system_cpu | 547000 | DDR boost floor | (a)(b) | no. should use? keep at floor. |
| DDR/available_frequencies | r--r--r-- root sysfs_devices_system_cpu | 547000 1353600 1555200 1708000 2092800 2736000 3187200 3686400 4224000 4761600 | DDR OPP list | (a) | no. |
| DDR/24091000.qcom,bwmon-ddr/min_freq | rw-r--r-- root sysfs_devices_system_cpu | 547000 | bwmon floor | (b) | no. deploy: targetresourceconfigs.xml:184 (opcode 0xC/0xF). |
| DDR/24091000.qcom,bwmon-ddr/max_freq | rw-r--r-- root sysfs_devices_system_cpu | 4761600 | bwmon ceiling | (a) DDR cap | no (deploy: targetresourceconfigs.xml:186). should use? yes for thermal DDR cap, or leave to stock. |
| DDR/24091000.qcom,bwmon-ddr/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 547000 | current | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/idle_mbps | rw-r--r-- root sysfs_devices_system_cpu | 1600 | idle threshold MB/s | (b) key | no (deploy: :182). should use? key knob for screen-off. |
| DDR/24091000.qcom,bwmon-ddr/idle_length | rw-r--r-- root sysfs_devices_system_cpu | 1 | idle samples | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/sample_ms | rw-r--r-- root sysfs_devices_system_cpu | 10 | sample period ms | (b) | no (deploy: :180). |
| DDR/24091000.qcom,bwmon-ddr/window_ms | rw-r--r-- root sysfs_devices_system_cpu | 40 | window ms | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/up_thres | rw-r--r-- root sysfs_devices_system_cpu | 10 | up threshold % | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/down_thres | rw-r--r-- root sysfs_devices_system_cpu | 30 | down threshold % | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/up_scale | rw-r--r-- root sysfs_devices_system_cpu | 250 | up scale | (b) | no (deploy: :167). |
| DDR/24091000.qcom,bwmon-ddr/down_count | rw-r--r-- root sysfs_devices_system_cpu | 3 | down count | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/decay_rate | rw-r--r-- root sysfs_devices_system_cpu | 90 | decay | (b) | no (deploy: :170). |
| DDR/24091000.qcom,bwmon-ddr/io_percent | rw-r--r-- root sysfs_devices_system_cpu | 80 | IO % | (b) | no (deploy: :172). |
| DDR/24091000.qcom,bwmon-ddr/low_power_io_percent | rw-r--r-- root sysfs_devices_system_cpu | 0 | LP IO % | (b) | no (deploy: :177). |
| DDR/24091000.qcom,bwmon-ddr/ab_scale | rw-r--r-- root sysfs_devices_system_cpu | 100 | AB scale | (b) | no (deploy: :189). |
| DDR/24091000.qcom,bwmon-ddr/mbps_zones | rw-r--r-- root sysfs_devices_system_cpu | 2086 5161 5931 6515 7980 10437 12157 14060 16113 | MB/s zone edges | (b) | no. |
| DDR/24091000.qcom,bwmon-ddr/hyst_length, hist_memory, hyst_trigger_count, guard_band_mbps, throttle_adj, second_* , sched_boost_freq, use_sched_boost, max_low_power_cluster_freqs, bw_step | (see values) | hyst 0, hist 20, trig 3, guard 0, throttle 0, second_ab 0, second_vote 0, sched_boost 0, use_sched_boost 0, lp_cluster 0, bw_step 190 | misc bwmon tuning | (b) | no. |
| DDRQOS/* | group | hw_max 1, hw_min 0, cur 1, available "0 1" | DDRQOS disabled stub | none | no. |

Group `DDRQOS` also has a `memlat` dir and `soc:qcom,memlat:ddrqos:{gold,prime,prime-latfloor}` voters, all reading min 0, max 1, cur 0 (disabled). Not useful for the port.

| path | mode owner label | value | controls | relevant | engine usage |
|---|---|---|---|---|---|
| L3/hw_min_freq | r--r--r-- root sysfs_devices_system_cpu | 364800 kHz | L3 floor | (b) | no. |
| L3/hw_max_freq | r--r--r-- root sysfs_devices_system_cpu | 1804800 kHz | L3 ceiling | (a) | no. |
| L3/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 1497600 kHz | current L3 | (b) not idle | no. |
| L3/boost_freq | rw-rw-r-- root sysfs_devices_system_cpu | 364800 | L3 boost floor | (a)(b) | no. |
| L3/available_frequencies | r--r--r-- root sysfs_devices_system_cpu | 364800 518400 614400 806400 902400 998400 1094400 1209600 1344000 1497600 1593600 1804800 | L3 OPPs | (a) | no. |
| L3/memlat/sampling_cur_freq | (not captured) | 1593600 | current sampled freq | (b) | no. |
| L3/soc:qcom,memlat:l3:gold/max_freq | (not captured) | 1804800 | voter cap | (a) | no. |
| L3/soc:qcom,memlat:l3:gold/min_freq | (not captured) | 364800 | voter floor | (b) | no. |
| L3/soc:qcom,memlat:l3:gold/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 902400 | voter current | (b) | no. |
| L3/soc:qcom,memlat:l3:prime/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 364800 | voter current | (b) | no. |
| L3/soc:qcom,memlat:l3:prime-compute/max_freq | (not captured) | 1804800 | voter cap | (a) | no. |
| L3/soc:qcom,memlat:l3:silver/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 1209600 | voter current | (b) | no. |
| L3/soc:qcom,memlat:l3:*/ipm_ceil, freq_scale_*, wb_* | (not captured) | gold ipm 4000, prime ipm 20000, silver 400; freq_scale 5000 / pct 0 | memlat tuning | (b) | no. |
| LLCC/hw_min_freq | r--r--r-- root sysfs_devices_system_cpu | 350000 kHz | LLCC floor | (b) | no. |
| LLCC/hw_max_freq | r--r--r-- root sysfs_devices_system_cpu | 1211200 kHz | LLCC ceiling | (a) | no. |
| LLCC/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 600000 kHz | current LLCC | (b) | no. |
| LLCC/boost_freq | rw-rw-r-- root sysfs_devices_system_cpu | 350000 | LLCC boost | (a)(b) | no. |
| LLCC/available_frequencies | r--r--r-- root sysfs_devices_system_cpu | 350000 533000 600000 806000 933000 1066000 1211200 | LLCC OPPs | (a) | no. |
| LLCC/240b7400.qcom,bwmon-llcc/min_freq | rw-r--r-- root sysfs_devices_system_cpu | 350000 | bwmon floor | (b) | no (deploy: targetresourceconfigs.xml:123 opcode 0x6/0x11, for tuna,kera only). |
| LLCC/240b7400.qcom,bwmon-llcc/max_freq | rw-r--r-- root sysfs_devices_system_cpu | 1211200 | bwmon ceiling | (a) LLCC cap | no (deploy: :124). should use? yes for thermal LLCC cap, or leave to stock. |
| LLCC/240b7400.qcom,bwmon-llcc/cur_freq | r--r--r-- root sysfs_devices_system_cpu | 350000 | current | (b) | no. |
| LLCC/240b7400.qcom,bwmon-llcc/sample_ms | rw-r--r-- root sysfs_devices_system_cpu | 4 | sample ms | (b) | no (deploy: :121). |
| LLCC/240b7400.qcom,bwmon-llcc/window_ms | rw-r--r-- root sysfs_devices_system_cpu | 40 | window ms | (b) | no (deploy: :122). |
| LLCC/240b7400.qcom,bwmon-llcc/idle_mbps | rw-r--r-- root sysfs_devices_system_cpu | 1600 | idle MB/s | (b) key | no. |
| LLCC/240b7400.qcom,bwmon-llcc/second_vote_limit | rw-r--r-- root sysfs_devices_system_cpu | 1209600 | second vote cap | (a) | no. |
| LLCC/240b7400.qcom,bwmon-llcc/up_thres, down_thres, up_scale, down_count, decay_rate, io_percent, ab_scale, second_ab_scale, mbps_zones (5340 8132 9155 12298 14236 16265 18478) | rw-r--r-- root sysfs_devices_system_cpu | up 10, down 30, up_scale 250, down_count 3, decay 90, io 80, ab 100, second_ab 0 | bwmon tuning | (b) | no (deploy: :117-126 for ab_scale/io/decay). |
| LLCC/soc:qcom,memlat:llcc:gold/max_freq | (not captured) | 1211200 | voter cap | (a) | no. |
| LLCC/soc:qcom,memlat:llcc:gold-compute/max_freq | (not captured) | 600000 | voter cap | (a) | no. |
| LLCC/soc:qcom,memlat:llcc:silver/min_freq | (not captured) | 350000 | voter floor | (b) | no. |
| LLCC/soc:qcom,memlat:llcc:gold/ipm_ceil | r--r--r--? (rw-r--r--) root sysfs_devices_system_cpu | 400 | IPM ceiling | (b) | no (deploy: targetresourceconfigs.xml:202 opcode 0xD/0x9). |
| memlat_settings/sample_ms | rw-r--r-- root sysfs_devices_system_cpu | 8 | memlat sample ms | (b) | no. |
| memlat_settings/cpucp_sample_ms | rw-r--r-- root sysfs_devices_system_cpu | 8 | CPUCP sample ms | (b) | no. |
| memlat_settings/cpucp_log_level | rw-r--r-- root sysfs_devices_system_cpu | 0 | CPUCP log verbosity | telemetry | no. |
| memlat_settings/flush_cpucp_log | rw-r--r-- root sysfs_devices_system_cpu | "Echo here to flush cpucp logs" | write-to-flush | not relevant | no. Do not write. |
| memlat_settings/hlos_cpucp_offset | r--r--r-- root sysfs_devices_system_cpu | 5604337 | offset | not relevant | no. |

Note: `DDR/memlat/*`, `DDR/soc:qcom,memlat:ddr:{gold,prime,silver,prime-latfloor,gold-compute}` and `LLCC/memlat/*` have min/max/cur/freq_map/ipm_ceil/freq_scale nodes. Values captured: DDR gold min 547000 max 4761600 cur 547000 ipm 400; DDR prime ipm 400 max 4761600; DDR prime-latfloor ipm 25000; DDR gold-compute max 1555000; DDR silver ipm 400. Labels for these were captured only for `soc:qcom,memlat:ddr:gold`: `-rw-r--r-- root sysfs_devices_system_cpu` for tunables, `-r--r--r--` for cur_freq and freq_map.

### 5. Cooling devices (GPU / DDR / LLCC / L3 related)

Found via `/sys/class/thermal/cooling_device*/type` grep for gpu, kgsl, ddr, llcc, l3, bus, cdsp. Only these matched.

| path | mode owner label | value | controls | relevant | engine usage |
|---|---|---|---|---|---|
| cooling_device37 (type=kgsl) | cur_state rw-r--r-- root sysfs_thermal; max_state r--r--r--; type r--r--r-- | cur 0, max 10 | KGSL thermal cooling | (a) | devices.rs:400 does NOT map "kgsl" (test at devices.rs:507 asserts None). Not exposed to AIDL. |
| cooling_device39 (type=gpu) | cur_state rw-r--r-- root sysfs_thermal; max_state r--r--r--; type r--r--r-- | cur 5, max 10 | GPU thermal cooling (state index, not MHz) | (a) | devices.rs:400 maps "gpu" to AIDL Gpu. Written via devices.rs:98 (cur_state actuator, clamped to max_state). should use? yes, this is the engine's GPU cap path. |
| cooling_device40 (type=cdsp_hw), 41 (cdsp) | not GPU | 0 / 1 | not GPU | none | no. Listed for completeness. |

Non-GPU/bus cdev types that also exist (not read): `thermal-devfreq-0` is mapped to Gpu at devices.rs:400, but no such cooling_device is present on this device (no match in the type grep). `devfreq-3d00000.qcom,kgsl-3d0` also maps to Gpu (devices.rs:400) and is not present as a cdev type here either.

### 6. Engine usage (grep results)

Searched: crates (`kgsl|devfreq|bus_dcvs|memlat|bwmon|llcc|max_gpuclk|thermal_pwrlevel|pwrlevel|gpuclk|gpu_busy|bus_split|force_*|idle_timer|cooling_device|DDRQOS|hw_max_freq|boost_freq|gpu`), deploy (same plus `gpu|GPU|ddr`).

- kgsl-3d0 path nodes: used by engine? NO direct sysfs path. Only the devfreq name string `devfreq-3d00000.qcom,kgsl-3d0` appears (thermal-sysfs/src/devices.rs:400, maps to AIDL Gpu). Test at devices.rs:507 asserts "kgsl" (cdev 37) is not mapped.
- devfreq kgsl-busmon: no references.
- bus_dcvs / memlat / bwmon / llcc / DDR / L3 / LLCC / DDRQOS: NO references in any Rust crate. Deploy only: `deploy\targetresourceconfigs.xml` lines 107-138, 117-126, 167-189, 202, 207 (QTI perf opcodes for `/sys/devices/system/cpu/bus_dcvs/...`).
  - deploy lines 129-138 and 107-114 name `bwmon-llcc-prime` and `bwmon-llcc-gold`. These do not exist on this device. Ignore them.
  - deploy lines 117-126, 167-189, 202, 207 name paths that do exist on this device.
- GPU cooling cdev 39 ("gpu"): devices.rs:400 (type map), devices.rs:98 (cur_state actuator), devices.rs:27 (Actuator write, clamp to max_state).
- GPU TTJ zones gpu-0..gpu-5: devices.rs:17, 303-312; sensors.rs:442-443. Not GPU sysfs, but the GPU thermal input.
- boost.rs:23-24, 62-74, 123 parse `gpu:<level>` boost directives and call devs.boost_set("gpu", ...). Message-driven, not a sysfs node.

### 7. Recommendations for the Rust port

Screen-off idle candidates (pick a small set and gate it on screen state; values need sign-off before writing):
1. `kgsl/idle_timer` (80 ms, rw-rw-r--): shorter idle timeout while screen off.
2. `devfreq/3d00000.qcom,kgsl-3d0/max_freq` (510 MHz, rw-r--r--) or `kgsl/max_gpuclk`: screen-off cap, GPU already sits at 264 MHz idle.
3. `kgsl-busmon/max_freq` (1150 MHz, rw-r--r--): lower GPU BW ceiling for screen-off.
4. `DDR/24091000.qcom,bwmon-ddr/idle_mbps` (1600) and `LLCC/240b7400.qcom,bwmon-llcc/idle_mbps` (1600): read-only or tune.
5. `DDR/24091000.qcom,bwmon-ddr/max_freq` (4761600) and `LLCC/.../max_freq` (1211200): DDR/LLCC thermal caps (writable, root).
6. `DDR/boost_freq`, `L3/boost_freq`, `LLCC/boost_freq` (rw-rw-r--): keep at floor during screen-off.
7. Read-only signals: `kgsl/gpu_busy_percentage`, `devfreq/.../gpu_load`, `kgsl/throttling`, `kgsl/thermal_pwrlevel`, `kgsl/temp`.

Do not write: `kgsl/force_clk_on`, `force_bus_on`, `force_rail_on` (keep 0), `kgsl/perfcounter`, `kgsl/snapshot/force_panic`, `memlat_settings/flush_cpucp_log`.

Labels and modes for DDRQOS/L3/LLCC group nodes were captured. Labels for individual memlat voter files were not captured (listed as "not captured" above).

---

## K-15 thermal framework inventory (POCO F7, SM8735, device 6fdc2e3a)

Read-only inventory. Only cat/ls/read were used. No node was written.

Notation: temp in m°C unless noted. Trip types: P = passive, H = hot, C = critical.
Zone file ownership for every `thermal_zoneN/temp` and `type`: `-r--r--r-- root root u:object_r:sysfs_thermal:s0`.
`mode`, `trip_point_*_temp`, `trip_point_*_hyst`: `-rw-r--r-- root root sysfs_thermal`.
No `polling_delay` or `polling_delay_passive` files exist on any zone.
All zones use policy `step_wise`.

### Summary

- 77 thermal zones (index 0-76). 73 enabled, 4 disabled (51, 52, 53, 62).
- 1 zone returns a read error: 73 `wireless` (`No data available`, ENODATA).
- 2 zones report the -273000 disconnected sentinel: 75 `sdr0`, 76 `mmw_ific0`.
- 66 cooling devices (index 0-65). All have `max_state` and `cur_state`.
- `thermal_message/` has 37 files plus `power/`, `subsystem`, `uevent`.
- `special_cpu_limit` does not exist on this device, but the engine watches and reads it.
- `/sys/class/power_debug/` has 9 entries.

### 1. Thermal zones

| idx | type | temp | mode | trips (type/temp) | note |
|---|---|---|---|---|---|
| 0 | aoss-0 | 35400 | en | P135 H125 | |
| 1 | cpu-2-0-0 | 44600 | en | P135 P105 P118 P120 H125 | CPU7 (prime) |
| 2 | cpu-2-0-1 | 41000 | en | P135 P105 P118 P120 H125 | |
| 3 | cpu-2-0-2 | 51700 | en | P135 P105 P118 P120 H125 | no engine use |
| 4 | cpu-1-0-0 | 43800 | en | P135 P105 P118 P120 H125 | |
| 5 | cpu-1-0-1 | 38200 | en | P135 P105 P118 P120 H125 | |
| 6 | cpu-1-1-0 | 38200 | en | P135 P105 P118 P120 H125 | |
| 7 | cpu-1-1-1 | 40200 | en | P135 P105 P118 P120 H125 | |
| 8 | aoss-1 | 40600 | en | P135 H125 | |
| 9 | cpuss-0-0 | 44600 | en | P135 H125 | |
| 10 | cpuss-0-1 | 45700 | en | P135 H125 | |
| 11 | cpu-1-2-0 | 44600 | en | P135 P105 P118 P120 H125 | |
| 12 | cpu-1-2-1 | 43000 | en | P135 P105 P118 P120 H125 | |
| 13 | cpu-1-3-0 | 51300 | en | P135 P105 P118 P120 H125 | |
| 14 | cpu-1-3-1 | 50100 | en | P135 P105 P118 P120 H125 | |
| 15 | cpu-1-4-0 | 44900 | en | P135 P105 P118 P120 H125 | |
| 16 | cpu-1-4-1 | 43400 | en | P135 P105 P118 P120 H125 | |
| 17 | cpu-0-0-0 | 46500 | en | P135 P105 P118 P120 H125 | |
| 18 | cpu-0-1-0 | 44900 | en | P135 P105 P118 P120 H125 | |
| 19 | aoss-2 | 37600 | en | P135 H125 | |
| 20 | camera-0 | 38400 | en | P135 H125 | |
| 21 | camera-1 | 37200 | en | P135 H125 | |
| 22 | video | 37200 | en | P135 H125 | |
| 23 | ddr-0 | 37200 | en | P135 H125 | |
| 24 | gpu-0 | 36400 | en | P135 P105 P105 H125 | |
| 25 | gpu-1 | 36000 | en | P135 P105 P105 H125 | |
| 26 | gpu-2 | 36400 | en | P135 P105 P105 H125 | |
| 27 | gpu-3 | 36000 | en | P135 P105 P105 H125 | |
| 28 | gpu-4 | 36000 | en | P135 P105 P105 H125 | |
| 29 | gpu-5 | 36400 | en | P135 P105 P105 H125 | |
| 30 | nsphvx-0 | 39600 | en | P135 P105 H125 | |
| 31 | nsphvx-1 | 38400 | en | P135 P105 H125 | |
| 32 | nsphmx-0 | 37600 | en | P135 P105 H125 | |
| 33 | nsphmx-1 | 38000 | en | P135 P105 H125 | |
| 34 | aoss-3 | 36900 | en | P135 H125 | |
| 35 | mdmss-0 | 35300 | en | P135 P102 P105 H125 | |
| 36 | mdmss-1 | 36100 | en | P135 P102 P105 H125 | |
| 37 | mdmss-2 | 35700 | en | P135 P102 P105 H125 | |
| 38 | mdmss-3 | 35700 | en | P135 P102 P105 H125 | |
| 39 | pmxr2230-bcl-lvl0 | 0 | en | P1 | BCL level, not a temp |
| 40 | pmxr2230-bcl-lvl1 | 0 | en | P1 | BCL level, not a temp |
| 41 | pmxr2230-bcl-lvl2 | 0 | en | P1 | BCL level, not a temp |
| 42 | vbat | 4135 | en | P2800 P2600 P2300 | **mV**, not m°C |
| 43 | pm7550ba-ibat-lvl0 | 187 | en | P10000 | **mA**, not m°C |
| 44 | pm7550ba-ibat-lvl1 | 1125 | en | P11500 | **mA**, not m°C |
| 45 | pm7550ba-bcl-lvl0 | 0 | en | P100 P100 P1 | BCL level |
| 46 | pm7550ba-bcl-lvl1 | 0 | en | P100 P100 P1 | BCL level |
| 47 | pm7550ba-bcl-lvl2 | 0 | en | P100 P100 P1 | BCL level |
| 48 | socd | 21 | en | P100 P100 P90 | **%**, not m°C |
| 49 | pmr735d_tz | 37000 | en | P95 H115 C145 | PMIC |
| 50 | pm8010n_tz | 37000 | en | P95 H115 C145 | PMIC |
| 51 | shell_front | 33200 | **disabled** | none | |
| 52 | shell_frame | 33200 | **disabled** | none | |
| 53 | shell_back | 33200 | **disabled** | none | |
| 54 | sys-therm-0 | 34464 | en | P125 P125 P78 P80 P125 P125 P125 P125 P125 | 9 trips, odd ordering |
| 55 | xo_therm | 35795 | en | P125 P125 | ADC |
| 56 | pa_therm0 | 34533 | en | P125 P125 | ADC |
| 57 | cpu_therm | 37766 | en | P125 P125 | ADC |
| 58 | pa_therm1 | 34948 | en | P125 P125 | ADC |
| 59 | quiet_therm | 35622 | en | P125 P125 | ADC |
| 60 | flash_therm | 35043 | en | P125 P125 | ADC |
| 61 | conn_therm2 | 32216 | en | P125 P125 | |
| 62 | battery | 33200 | **disabled** | none | engine uses power_supply instead |
| 63 | wifi_therm | 35459 | en | P125 P125 | ADC |
| 64 | display_therm | 35715 | en | P125 P125 | |
| 65 | charger_therm | 36208 | en | P125 P125 | ADC |
| 66 | batt_therm | 34996 | en | P125 P125 | ADC |
| 67 | conn_therm | 32345 | en | P125 P125 | |
| 68 | pm8550vs_g_tz | 34930 | en | P95 H115 C145 | PMIC |
| 69 | pmxr2230_tz | 38876 | en | P95 P115 C145 | PMIC |
| 70 | pm8550vs_d_tz | 33994 | en | P95 H115 C145 | PMIC |
| 71 | pm7550ba_tz | 32723 | en | P95 H115 C145 | PMIC |
| 72 | pm8550ve_f_tz | 34294 | en | P95 H115 C145 | PMIC |
| 73 | wireless | read error | en | none | `No data available` (ENODATA) |
| 74 | sdr0_pa | 27000 | en | P125 P125 | |
| 75 | sdr0 | -273000 | en | P125 P125 | disconnected sentinel |
| 76 | mmw_ific0 | -273000 | en | P125 P125 | disconnected sentinel |

Disabled: 51, 52, 53, 62. Invalid: 73 (error), 75 and 76 (-273000).

### Read cost (in-shell `read` loop, 200 reads per zone, includes shell loop overhead)

| zone | type | per read |
|---|---|---|
| 59 | quiet_therm | ~1550 us |
| 57 | cpu_therm | ~1565 us |
| 55 | xo_therm | ~1884 us |
| 56 | pa_therm0 | ~1926 us |
| 58 | pa_therm1 | ~1853 us |
| 60 | flash_therm | ~1887 us |
| 63 | wifi_therm | ~1597 us |
| 65 | charger_therm | ~1581 us |
| 66 | batt_therm | ~1573 us |
| 68 | pm8550vs_g_tz | ~1635 us |
| 54 | sys-therm-0 | ~1603 us |
| 62 | battery (disabled, no temp read) | n/a |
| 17 | cpu-0-0-0 | ~89 us |
| 0 | aoss-0 | ~86 to 147 us (noisy) |
| 49 | pmr735d_tz | ~142 us |
| 42 | vbat | ~195 us |
| 48 | socd | ~117 us |
| n/a | thermal_message/board_sensor_temp_comp | ~112 us |

The ADC and thermistor zones (xo, pa_therm0/1, quiet, cpu_therm, flash, wifi, charger, batt, sys-therm-0) cost about 1.5 to 1.9 ms per read. SoC/PMIC zones cost about 0.09 to 0.2 ms.

First pass with `adb shell su -c cat` gave 18 to 27 ms per zone. That number is mostly process spawn on the phone and is not a sysfs cost. Use the in-shell numbers above.

### 2. Cooling devices (66)

Every cooling device has `type`, `max_state`, `cur_state` (`-r--r--r-- root` for type and max_state, `-rw-r--r-- root` for cur_state, `sysfs_thermal`). The type string is the label. No separate label file exists.

| idx | type | max | cur | note |
|---|---|---|---|---|
| 0 | cpu-hotplug2 | 1 | 0 | |
| 1 | cpu-hotplug0 | 1 | 0 | |
| 2 | cpu-hotplug1 | 1 | 0 | |
| 3 | cpu-hotplug6 | 1 | 0 | |
| 4 | cpu-hotplug4 | 1 | 0 | |
| 5 | cpu-hotplug3 | 1 | 0 | |
| 6 | cpu-hotplug5 | 1 | 0 | |
| 7 | cpu-hotplug7 | 1 | 0 | |
| 8 | pause-cpu0 | 1 | 0 | |
| 9 | pause-cpu1 | 1 | 0 | |
| 10 | thermal-pause-1 | 1 | 0 | |
| 11 | thermal-pause-2 | 1 | 0 | |
| 12 | pause-cpu2 | 1 | 0 | |
| 13 | thermal-pause-3C | 1 | 0 | |
| 14 | thermal-pause-4 | 1 | 0 | |
| 15 | pause-cpu3 | 1 | 0 | |
| 16 | thermal-pause-8 | 1 | 0 | |
| 17 | pause-cpu4 | 1 | 0 | |
| 18 | thermal-pause-10 | 1 | 0 | |
| 19 | pause-cpu5 | 1 | 0 | |
| 20 | thermal-pause-20 | 1 | 0 | |
| 21 | pause-cpu6 | 1 | 0 | |
| 22 | pause-cpu7 | 1 | 0 | |
| 23 | thermal-pause-C0 | 1 | 0 | |
| 24 | thermal-pause-80 | 1 | 0 | |
| 25 | thermal-pause-40 | 1 | 0 | |
| 26 | cpufreq-cpu0 | 14 | 0 | |
| 27 | cpufreq-cpu2 | 22 | 0 | |
| 28 | cpufreq-cpu5 | 20 | 0 | |
| 29 | cpufreq-cpu7 | 22 | 0 | |
| 30 | ufs | 2 | 0 | |
| 31 | cpu-cluster0 | 14 | 0 | |
| 32 | cpu-cluster1 | 22 | 0 | |
| 33 | cpu-cluster2 | 20 | 0 | |
| 34 | cpu-cluster3 | 22 | **3** | currently capped |
| 35 | display-fps | 16 | 0 | |
| 36 | battery | 16 | 0 | |
| 37 | kgsl | 10 | 0 | |
| 38 | panel0-backlight | 255 | 255 | brightness |
| 39 | gpu | 10 | 5 | |
| 40 | cdsp_hw | 1 | 0 | |
| 41 | cdsp | 8 | 1 | |
| 42 | modem_vdd | 1 | 0 | |
| 43 | modem_lte_dsc | 255 | 0 | |
| 44 | modem_lte_sub1_dsc | 255 | 0 | |
| 45 | modem_nr_dsc | 255 | 0 | |
| 46 | modem_nr_sub1_dsc | 255 | 0 | |
| 47 | modem_nr_scg_dsc | 255 | 0 | |
| 48 | modem_nr_scg_sub1_dsc | 255 | 0 | |
| 49 | pa_lte_sdr0_dsc | 255 | 0 | |
| 50 | pa_lte_sdr0_sub1_dsc | 255 | 0 | |
| 51 | pa_nr_sdr0_dsc | 255 | 0 | |
| 52 | pa_nr_sdr0_sub1_dsc | 255 | 0 | |
| 53 | pa_nr_sdr0_scg_dsc | 255 | 0 | |
| 54 | pa_nr_sdr0_scg_sub1_dsc | 255 | 0 | |
| 55 | mmw0_dsc | 255 | 0 | |
| 56 | mmw0_sub1_dsc | 255 | 0 | |
| 57 | mmw1_dsc | 255 | 0 | |
| 58 | mmw1_sub1_dsc | 255 | 0 | |
| 59 | mmw2_dsc | 255 | 0 | |
| 60 | mmw2_sub1_dsc | 255 | 0 | |
| 61 | mmw3_dsc | 255 | 0 | |
| 62 | mmw3_sub1_dsc | 255 | 0 | |
| 63 | modem_bcl | 255 | 0 | |
| 64 | icnss_cdev1 | 5 | 0 | |
| 65 | icnss_cdev2 | 1 | 0 | |

### 3. thermal_message/ (mode, owner, value, meaning)

| file | mode / owner | value | meaning | engine use |
|---|---|---|---|---|
| ambient_sensor | rw-rw-r-- system:system | ABT-SENSOR | ambient sensor name | no |
| ambient_sensor_temp | rw-rw-r-- root:root | (empty) | ambient temp | no |
| balance_mode | rw-rw-r-- system:system | 0 | balance mode | no |
| board_sensor | rw-rw-r-- root:root | invalid | board sensor state | no |
| board_sensor_other_temp | rw-rw-r-- root:root | (empty) | | no |
| board_sensor_second_temp | rw-rw-r-- root:root | (empty) | | no |
| board_sensor_temp | rw-rw-r-- root:root | (empty) | board temp | no |
| board_sensor_temp_comp | rw-rw-r-- system:system | 0 | compensation added to VIRTUAL sensor | yes, sensors.rs:222 |
| boost | rw-rw-rw- root:root | boost:0 | boost request | yes, lib.rs:169, inotify lib.rs:435 |
| boot_complete | rw-rw-r-- root:root | 2 | boot state | no |
| charger_temp | rw-rw-r-- system:system | -1 | charger temp (-1 unknown) | yes, scene.rs:133 |
| cloud_game | rw-rw-r-- root:root | 0 | cloud game mode | no |
| cpu_limits | rw-rw-r-- root:root | (empty) | per-CPU caps `cpuN <kHz>` | yes, write devices.rs:15,29 |
| cpu_nolimit_temp | rw-rw-r-- system:system | 0 | | yes, scene.rs:139 |
| display_therm_temp | rw-rw-r-- root:root | 0 | display therm | no |
| dynamic_tj | rw-rw-r-- root:root | 0 | dynamic TJ | yes (read only), lib.rs:175, inotify lib.rs:436 |
| flash_state | rw-rw-r-- cameraserver | 0 | flash state | no |
| market_download_limit | rw-rw-r-- root:root | 0 | | no |
| modem_level | rw-rw-r-- root:root | 0 | | no |
| modem_limit | rw-rw-r-- root:root | 0 | | no |
| ntn_limit | rw-rw-r-- root:root | 0 | NTN limit | no |
| poor_modem_limit | rw-rw-r-- root:root | 0 | | no |
| sconfig | rw-rw-r-- system:system | 0 | scene config id | yes, scene.rs:27, lib.rs:434 |
| screen_state | rw-rw-r-- system:system | 0 | screen on/off | yes, scene.rs:127 |
| super_hdr | rw-rw-r-- root:root | 0 | | no |
| temp_state | rw-rw-r-- root:root | 0 | | no |
| thermal_max_brightness | rw-rw-r-- root:root | 0 | | no |
| torch_level | rw-rw-r-- root:root | 0 | | no |
| torch_real_level | rw-rw-r-- cameraserver | -1 | | no |
| usb_online | rw-rw-r-- root:root | 1 | USB online | yes, scene.rs:123 |
| voice_limit | rw-rw-r-- root:root | 0 | | no |
| wifi_limit | rw-rw-r-- root:root | 0 | | no |
| uevent | r--r--r-- root:root | (kernel uevent) | | no (netlink used) |
| boot_complete | see above | | | |
| special_cpu_limit | **absent on device** | | | read lib.rs:184, inotify lib.rs:437 (fails silently) |

`power/` in thermal_message: runtime PM only (control=auto, runtime_status=unsupported). Not used.

### 4. /sys/class/power_debug/

| file | mode / owner | value | meaning | port use |
|---|---|---|---|---|
| cxvt_state | rw-rw-r-- root | per-DRV vote list (`owen DRV: n, vote: m`) | CXVT vote state | no |
| ddrvt_state | rw-rw-r-- root | (empty) | DDR VT state | no |
| debug_suspend | rw-rw-r-- system | 0x0 | suspend debug | no |
| llcvt_state | rw-rw-r-- root | `status: 0x0` | LLC VT state | no |
| power_mode | rw-rw-r-- root | 0 | power mode | no |
| subsystem_sleep_state | rw-rw-r-- root | per-subsystem sleep counters | sleep stats | no |
| temp_aware | rw-rw-r-- system | 10 | temp-aware value | no direct path in repo; TEMP_AWARE sim sensor path comes from the encrypted profile at runtime |
| wakeup_device_list | rw-rw-r-- root | (empty) | | no |
| mi_power_device | symlink | | | no |

### 5. Port cross-reference (Nish-thermalizer/crates and deploy)

### 5a. Thermal zones

Source for every thermal zone read: `crates/thermal-sysfs/src/sensors.rs` `discover()` at lines 96-126 reads all `thermal_zone*/type`. Each name maps to `thermal_zone{N}/temp`.

| zone type | used by engine | where | should use? |
|---|---|---|---|
| cpu-0-0-0 | yes | sensors.rs:436 (CPU0), devices.rs:20 (TTJ cpu list) | yes |
| cpu-0-1-0 | yes | sensors.rs:436 (CPU1) | yes |
| cpu-1-0-0 | yes | sensors.rs:436 (CPU2), devices.rs:19 | yes |
| cpu-1-1-0 | yes | sensors.rs:436 (CPU3) | yes |
| cpu-1-2-0 | yes | sensors.rs:437 (CPU4), devices.rs:19 | yes |
| cpu-1-3-0 | yes | sensors.rs:437 (CPU5), devices.rs:19 | yes |
| cpu-1-4-0 | yes | sensors.rs:437 (CPU6), devices.rs:19 | yes |
| cpu-2-0-0 | yes | sensors.rs:437 (CPU7), devices.rs:19 | yes |
| cpu-2-0-1 | TTJ only | devices.rs:19 | already in TTJ list |
| cpu-1-0-1 | TTJ only | devices.rs:19 | already in TTJ list |
| cpu-1-4-1 | TTJ only | devices.rs:20 | already in TTJ list |
| gpu-0..gpu-5 | yes | sensors.rs:442 (GPU0-5), devices.rs:17 (TTJ GPU) | yes |
| nsphvx-0, nsphvx-1 | yes | sensors.rs:446 (nsp0, nsp1) | yes |
| nsphmx-0, nsphmx-1 | yes | sensors.rs:446 (nsp3, nsp4) | yes |
| battery (zone 62, disabled) | no (reads power_supply instead) | sensors.rs:172-173 | no, correct |
| batt_therm (zone 66) | fallback only | sensors.rs:178 | keep as fallback |
| vbat (zone 42) | yes | sensors.rs:299-300, 457 (BCL voltage, reads mV) | yes |
| pm7550ba-ibat-lvl0 (zone 43) | yes | sensors.rs:456 | yes |
| socd (zone 48) | yes | sensors.rs:458 | yes |
| sys-therm-3 | named, not on device | sensors.rs:450 (comment only) | no |
| aoss-*, cpuss-*, cpu-1-1-1, cpu-1-2-1, cpu-1-3-1, cpu-1-0-*, camera-*, video, ddr-0, mdmss-*, pmxr2230-bcl-*, pm7550ba-bcl-*, pmr735d_tz, pm8010n_tz, pm8550*_tz, pmxr2230_tz, pm7550ba_tz, shell_*, xo_therm, pa_therm0/1, cpu_therm, quiet_therm, flash_therm, conn_therm/2, wifi_therm, display_therm, charger_therm, wireless, sdr0, sdr0_pa, mmw_ific0, sys-therm-0 | no | none | see notes below |

Notes on the "no" rows:
- The port reads no ADC or PMIC zone by name. Those are only useful if the profile's `VIRTUAL-SENSOR0` members include them. The members are defined in the runtime profile, which is not in the repo (`thermal-config/src/profile.rs` parses them). Check the decrypted profile before deciding.
- `cpu-1-1-1`, `cpu-1-2-1`, `cpu-1-3-1`, `cpuss-0-*`, `aoss-*` are not used. Candidates to add to a sensor table only if the stock HAL does (not verified here).
- `pmxr2230-bcl-*` and `pm7550ba-bcl-*` (values 0 or level codes) are not temperatures. Do not expose them as temps.

### 5b. Cooling devices

Source: `crates/thermal-sysfs/src/devices.rs:384-420` (`read_aidl_cooling_devices` and `aidl_cooling_type`). The port reads every `cooling_device*` and maps only the types listed in `aidl_cooling_type`. Unmapped devices are not exposed through AIDL.

| cdev type | used | where | should use? |
|---|---|---|---|
| battery (36) | yes, AIDL Battery | devices.rs:398 | yes |
| cdsp, cdsp_hw (41, 40) | yes, AIDL Npu | devices.rs:399 | yes |
| gpu (39) | yes, AIDL Gpu | devices.rs:400 | yes |
| display-fps (35) | yes, AIDL Display | devices.rs:401 | yes |
| modem_lte_dsc (43), modem_nr_dsc (45), modem_nr_scg_dsc (47) | yes, AIDL Modem | devices.rs:403 | yes |
| modem_lte_sub1_dsc, modem_nr_sub1_dsc, modem_nr_scg_sub1_dsc, modem_bcl, modem_vdd | no | none | should consider modem_bcl, modem_vdd (unverified) |
| thermal-pause-1, -2, -4, -8, -10, -20, -40, -80 (10, 11, 14, 16, 18, 20, 25, 24) | yes, AIDL Cpu | devices.rs:405-406 | yes |
| thermal-pause-3C, thermal-pause-C0 (13, 23) | no | none | no (not in stock map) |
| cpufreq-cpu0, cpufreq-cpu2, cpufreq-cpu5, cpufreq-cpu7 (26-29) | yes, AIDL Cpu | devices.rs:409 (digit match) | yes |
| cpu-cluster0..cpu-cluster3 (31-34) | written by name only | boost.rs:120 writes `cpu-cluster{c}` for c in 0..5 (CLUSTERS=5) | cluster4 does not exist on this device; boost.rs:120 must skip absent names |
| cpu-hotplug0-7 (0-7), pause-cpu0-7 (8, 9, 12, 15, 17, 19, 21, 22) | no | none | no |
| ufs (30) | no | none | no |
| kgsl (37) | no | none (tests only, devices.rs:507) | no |
| panel0-backlight (38) | no | none | no (brightness, handled elsewhere) |
| pa_lte_sdr0_dsc, pa_lte_sdr0_sub1_dsc, pa_nr_sdr0_dsc, pa_nr_sdr0_sub1_dsc, pa_nr_sdr0_scg_dsc, pa_nr_sdr0_scg_sub1_dsc (49-54) | no | none | no, unless modem/PA AIDL is needed |
| mmw0..mmw3 dsc (55-62) | no | none | no |
| icnss_cdev1, icnss_cdev2 (64, 65) | no | none | no |

### 5c. thermal_message files

| file | used by engine | where | should use? |
|---|---|---|---|
| sconfig | yes | scene.rs:27, 12-13, 154; lib.rs:434 | yes |
| screen_state | yes | scene.rs:127 | yes |
| usb_online | yes | scene.rs:123 | yes |
| charger_temp | yes | scene.rs:133 | yes |
| cpu_nolimit_temp | yes | scene.rs:139 | yes |
| board_sensor_temp_comp | yes | sensors.rs:222 | yes |
| boost | yes | lib.rs:169, 435; boost.rs:1 | yes |
| dynamic_tj | read only | lib.rs:175, 436 | yes |
| cpu_limits | yes (write) | devices.rs:15, 29; deploy rc:14 | yes |
| special_cpu_limit | read only, **file absent on device** | lib.rs:184, 437 | see finding below |
| ambient_sensor, ambient_sensor_temp | no | none | could feed a sensor if the profile needs ambient |
| balance_mode | no | none | no |
| board_sensor, board_sensor_other_temp, board_sensor_second_temp, board_sensor_temp | no | none | no |
| boot_complete | no | none | no |
| cloud_game | no | none | no |
| display_therm_temp | no | none | no |
| flash_state, torch_level, torch_real_level | no | none | no |
| market_download_limit, modem_level, modem_limit, ntn_limit, poor_modem_limit, voice_limit, wifi_limit | no | none | these are limit knobs; no engine code writes or reads them. Check with the team whether stock HAL uses them. |
| super_hdr, thermal_max_brightness | no | none | no |
| temp_state | no | none | no |
| uevent | no direct (netlink via thermal_sysfs) | lib.rs:415 comment | no |

### 5d. Finding: special_cpu_limit is missing on this device

`special_cpu_limit` is not in `/sys/class/thermal/thermal_message/` on this phone. The engine:
- reads it at `crates/thermal-engine/src/lib.rs:184`. The read fails and the handler returns, so nothing breaks.
- adds an inotify watch at `crates/thermal-engine/src/lib.rs:437`. That watch fails silently (`add_w` returns -1).

This is harmless at runtime, but the `*SPECIAL-CPU-LIMIT*` monitor rules never receive input on this device. Decide whether this node is expected from the ColorOS vendor. If not, document it or drop the watch.

### 6. Per-tick reads (engine)

Each pass of `step_cycle` (`crates/thermal-engine/src/lib.rs:192-222`) does the following:

1. `refresh_virtual_and_simulated()` when `now >= next_virtual_refresh_ms` (lib.rs:198). It reads `board_sensor_temp_comp` (1 read), the simulated sensor files from the profile (BAT_SOC, TEMP_AWARE), and every `VIRTUAL-SENSOR0` member. Members with weight 0 are skipped. Members reporting 0, -40000, or 125000 are re-read once (sensors.rs:230-234).
2. `evaluate_due(...)`, which runs monitor and SIC/SS rules. Each rule reads its own sensor through `read_sensor_mc` (algo_monitor.rs:84, algo_ss.rs:82).
3. `read_aidl_temperatures(None)` (lib.rs:219), **unconditional every pass**. It calls `refresh_virtual_and_simulated()` again (sensors.rs:316), so the virtual refresh runs twice per pass.
   Direct sysfs reads in this call:
   - cpu-0-0-0, cpu-0-1-0, cpu-1-0-0, cpu-1-1-0, cpu-1-2-0, cpu-1-3-0, cpu-1-4-0, cpu-2-0-0: 8
   - gpu-0..gpu-5: 6
   - nsphvx-0, nsphvx-1, nsphmx-0, nsphmx-1: 4
   - battery: `/sys/class/power_supply/battery/temp` (1). `batt_therm` is read only if that value is out of range.
   - pm7550ba-ibat-lvl0: 1
   - vbat: 1
   - socd: 1
   - skin: no direct read (uses the VIRTUAL history)
   
   Total: **22 direct reads** per pass, plus the virtual refresh.
4. `read_aidl_cooling_devices(None)` (lib.rs:220) reads all cooling devices. This is not counted here.

### Measured cost

- The 22 direct reads are all SoC/PMIC-class zones (cpu, gpu, nsp, vbat, socd, ibat) plus the power_supply battery node. Measured in-shell at about 90 us per read including shell loop overhead, so about **2 ms** for the 22 reads. The virtual refresh and cdev reads add more.
- Not measured: the actual engine. The Rust binary was not run here, so this is an estimate from in-shell reads, not a profile of the engine.
- Risk: any ADC zone added to `VIRTUAL-SENSOR0` costs about 1.5 to 1.9 ms per read, and the retry path (sensors.rs:231-233) can double that. Each `VIRTUAL-SENSOR0` member on an ADC zone adds about 2 ms per refresh, and the refresh runs twice per pass.

### Skipped or not checked

- Profile contents (VIRTUAL-SENSOR0 members, TEMP_AWARE and BAT_SOC paths) are runtime-encrypted and were not read. The "should use" answers for ADC zones depend on them.
- Cooling device labels: the type string is the only label. No separate label files.
- The engine was not run, so the tick cost is estimated only.

---

## K-17: Battery and charging kernel nodes (POCO F7 / SM8735, device 6fdc2e3a)

Read-only inventory. Values captured live with `su -c cat`. Phone was on USB-C PD (usb online=1, status=Charging, battery at 79%) at capture time, so overnight-drain (unplugged) readings are NOT yet captured.

Legend: (a) = charge thermal control relevance, (b) = overnight drain measurement relevance.

### 1. Supply classes present

| Class | Present | Notes |
|---|---|---|
| `/sys/class/power_supply/` | battery, usb, wireless, ucsi-source-psy-soc:...ucsi1 | 4 supplies |
| `/sys/class/oplus_chg/` | ac, battery, common, usb, wireless | ColorOS vendor layer, about 230 files total |
| `/sys/class/xm_power/` | battery, charger, fuelgauge, fg_master, cp_master, typec, hw_monitor, charge_log | Most are symlinks into `soc:mca_*` platform devices; real attributes in fg_master, cp_master, typec, charger/charger_thermal, charger/smart_charge |
| `/sys/class/qcom-battery/` | present | Qualcomm-side mirror, about 33 files |
| `/sys/class/thermal/cooling_device36` | type=`battery`, cur_state=0, max_state=16 | The only charge-current actuator the engine uses (see section 4) |

### 2. Charge-current controls (the critical set)

| Path | mode owner label | Value | Controls | (a) charge thermal | (b) drain |
|---|---|---|---|---|---|
| `/sys/class/xm_power/charger/charger_thermal/wired_chg_curr` | `-rw-rw-r-- root root sysfs_thermal` | 10600000 | Thermal wired charge current cap (uA). Written by the stock MCA charger-thermal path, not by mi_thermald source in this repo | Primary wired charge-current limit. Writable. Engine does NOT write it | no |
| `/sys/class/xm_power/charger/charger_thermal/wired_chg_curr2` | `-rw-rw-r-- root root sysfs_thermal` | 10600000 | Second wired channel cap (uA) | Yes, second channel | no |
| `/sys/class/xm_power/charger/charger_thermal/wired_ctrl_limit` | `-rw-rw-r-- system system sysfs_thermal` | 0 | Wired control limit (0 = none) | Yes, control-limit gate | no |
| `/sys/class/xm_power/charger/charger_thermal/wired_thermal_remove` | `-rw-rw-r-- root root sysfs_thermal` | 0 | Remove-thermal flag for wired path | Flag only | no |
| `/sys/class/xm_power/charger/charger_thermal/wireless_chg_curr` | `-rw-rw-r-- root root sysfs_thermal` | 0 | Wireless charge current cap | Wireless only | no |
| `/sys/class/xm_power/charger/charger_thermal/wireless_ctrl_limit` | `-rw-rw-r-- system system sysfs_thermal` | 0 | Wireless control limit | Wireless only | no |
| `/sys/class/xm_power/charger/charger_thermal/wireless_mag_ctrl_limit` | `-rw-rw-r-- root root sysfs_thermal` | 0 | Magnetic wireless limit | Wireless only | no |
| `/sys/class/xm_power/charger/charger_thermal/wls_quick_chg_control_limit` | `-rw-rw-r-- system system sysfs_thermal` | 0 | Wireless quick-charge limit | Wireless only | no |
| `/sys/class/xm_power/charger/charger_thermal/wired_thermal_remove` / `wireless_thermal_remove` | `-rw-rw-r-- root root` | 0 | Thermal-removed flags | Flags | no |
| `/sys/class/xm_power/charger/smart_charge/smart_ichg` | `-rw-rw-r-- system system vendor_sysfs_smart_charge` | 0 | Smart-charge ICHG override (uA) | Yes, if non-zero it caps charge current | no |
| `/sys/class/xm_power/charger/smart_charge/smart_fv` | `-rw-rw-r-- root root` | 0 | Smart-charge float voltage override | Voltage side | no |
| `/sys/class/xm_power/charger/smart_charge/smart_sic_mode` | `-rw-rw-r-- root root` | 0 | SIC mode switch | Mode selector | no |
| `/sys/class/xm_power/charger/smart_charge/smart_chg`, `smart_batt`, `smart_night` | `-rw-rw---- system system` | not read (no read perm for shell) | Smart charge enables | Enables | no |
| `/sys/class/xm_power/charger/smart_charge/board_temp`, `scene` | `-rw-rw-r-- root/system` | 0 | Board temp and scene feed | Inputs | no |
| `/sys/class/power_supply/battery/charge_control_limit` | `-rw-rw-r-- root root vendor_sysfs_battery_supply` | 0 | Generic PS charge-control limit | Yes, generic knob | no |
| `/sys/class/power_supply/battery/charge_control_limit_max` | `-r--r--r-- root root` | 16 | Max of the above | Range | no |
| `/sys/class/power_supply/battery/constant_charge_current` | `-r--r--r-- root root` | 0 | Current CC setpoint (uA), read-only here | Read-only view | no |
| `/sys/class/power_supply/battery/constant_charge_current_max` | `-r--r--r-- root root` | 0 | Max CC (uA), read-only | Read-only | no |
| `/sys/class/power_supply/battery/input_current_limit` | `-r--r--r-- root root` | 0 | Input ICL (uA) read-only | Read-only | no |
| `/sys/class/power_supply/usb/input_current_limit` | `-rw-r--r-- root root vendor_sysfs_usb_supply` | 0 | Input ICL on USB | Yes (writable) | no |
| `/sys/class/power_supply/usb/current_max` | `-r--r--r-- root root` | 0 | Advertised max (uA) | Read-only | no |
| `/sys/class/power_supply/wireless/input_current_limit` | `-r--r--r-- root root` | 0 | Wireless ICL read-only | Read-only | no |
| `/sys/class/oplus_chg/battery/mmi_charging_enable` | `-rw-rw-r-- system system vendor_sysfs_oplus_chg` | 1 | MMI global charge enable. 1 = allowed | Yes, can hard-disable charging | no |
| `/sys/class/oplus_chg/battery/cool_down` | `-rw-rw-r-- system system` | 0 | ColorOS cool-down level (charge throttle) | Yes, throttle level | no |
| `/sys/class/oplus_chg/battery/normal_cool_down` | `-rw-rw-rw- system system` | 0 | Normal-mode cool-down | Yes | no |
| `/sys/class/oplus_chg/battery/normal_current_now` | `-rw-rw-rw- system system` | 0 | Normal-mode current (uA) | Reads 0, not the real current | no (use power_supply/battery/current_now) |
| `/sys/class/oplus_chg/battery/slow_chg_en` | `-rw-rw-r-- system system` | 0,0,0,0 | Slow-charge enable per channel | Yes | no |
| `/sys/class/oplus_chg/battery/ship_mode` | `-rw-rw-r-- system system` | 0 | Ship mode | No | no |
| `/sys/class/oplus_chg/battery/em_mode` | `-rw-rw-r-- system system` | 0 | Emergency mode | Maybe | no |
| `/sys/class/oplus_chg/battery/fast_charge` | `-r--r--r-- system system` | 0 | Fast-charge flag | Read | no |
| `/sys/class/oplus_chg/battery/voocchg_ing` | `-r--r--r-- system system` | 0 | VOOC active flag | Read | no |
| `/sys/class/oplus_chg/battery/ppschg_ing`, `ppschg_power` | `-r--r--r-- system system` | 0, 0 | PPS active and power | Read | no |
| `/sys/class/oplus_chg/battery/chg_up_limit` (common) | `-rw-rw-r-- system system` | 0,80,0,80,2 | Charge upper-limit (SOC cap) | Policy | no |
| `/sys/class/oplus_chg/common/chg_olc_config` | `-rw-rw-r-- system system` | empty | OLC config | Policy | no |
| `/sys/class/oplus_chg/common/non_standard_chg_switch` | `-rw-rw-r-- system system` | 0 | Non-standard charger switch | Policy | no |
| `/sys/class/oplus_chg/common/adapter_power` | `-rw-rw-r-- system system` | 2500 | Adapter power (mW?) | Read | no |
| `/sys/class/oplus_chg/common/device_power` | `-rw-rw-r-- system system` | 90000 | Device max power (mW): 90 W | Read | no |
| `/sys/class/oplus_chg/common/cpa_power` | `-rw-rw-r-- system system` | 2500 | CPA power | Read | no |
| `/sys/class/oplus_chg/usb/input_current_now` | `-r--r--r-- system system` | 456 | USB input current (mA) | Read | yes, wall-side input |
| `/sys/class/oplus_chg/wireless/current_now` | `-r--r--r-- system system` | -393000 | Wireless current (uA, negative sign) | Read | no (wireless idle) |
| `/sys/class/qcom-battery/pmic_ibat` | `-r--r--r-- root root` | -68 | PMIC battery current (mA?) | Read | yes, alt current source |
| `/sys/class/qcom-battery/power_max`, `real_type`, `usb_real_type` | `-r--r--r-- root root` | 0 / SDP | Power max and real charger type | Read | no |
| `/sys/class/xm_power/fg_master/ibatt` | `-r--r----- root root` | -90000 | Battery current (uA), sign negative while charging | Read | yes |
| `/sys/class/xm_power/cp_master/ibus` | `-r--r----- root root` | 3 | Charge-pump input bus current | Read | no |
| `/sys/class/xm_power/chargerpump/cp_mode` | `-rw-rw-r-- root root sysfs` | empty | Charge-pump mode (write) | Charge-pump | no |

### 3. Battery and fuel gauge state (read)

| Path | mode owner label | Value | Controls / meaning | (a) | (b) |
|---|---|---|---|---|---|
| `/sys/class/power_supply/battery/status` | `-r--r--r-- root root vendor_sysfs_battery_supply` | Charging | Charge state | yes | yes (state gate) |
| `/sys/class/power_supply/battery/capacity` | `-rw-r--r-- root root` | 79 | UI SOC | no | yes |
| `/sys/class/power_supply/battery/capacity_level` | `-r--r--r-- root root` | Normal | Level bucket | no | no |
| `/sys/class/power_supply/battery/temp` | `-rw-r--r-- root root` | 328 | Battery temp (0.1 C), 32.8 C | yes, port reads it as battery sensor | yes |
| `/sys/class/power_supply/battery/current_now` | `-rw-rw-rw- system system vendor_sysfs_battery_supply` | -316000 (charging), -253000 (earlier) | **Instantaneous battery current, uA. Negative = into the pack (charging) in this kernel. Unplugged discharge expected positive, not yet verified** | no | **primary drain node** |
| `/sys/class/power_supply/battery/voltage_now` | `-r--r--r-- root root` | 4140000 | Pack voltage (uV), 4.14 V | no | yes |
| `/sys/class/power_supply/battery/voltage_ocv` | `-r--r--r-- root root` | 4140000 | Open-circuit voltage | no | yes |
| `/sys/class/power_supply/battery/voltage_max` | `-r--r--r-- root root` | 4897000 | Max voltage | no | no |
| `/sys/class/power_supply/battery/charge_counter` | `-r--r--r-- root root` | 4625000 | Remaining capacity (uAh) | no | yes (integrate) |
| `/sys/class/power_supply/battery/charge_full` | `-r--r--r-- root root` | 6111000 | Full capacity (uAh) | no | yes |
| `/sys/class/power_supply/battery/charge_full_design` | `-r--r--r-- root root` | 7550000 | Design capacity (uAh) | no | no |
| `/sys/class/power_supply/battery/cycle_count` | `-r--r--r-- root root` | 324 | Cycles | no | no |
| `/sys/class/power_supply/battery/health` | `-r--r--r-- root root` | Good | Health | no | no |
| `/sys/class/power_supply/battery/time_to_empty_now` | `-r--r--r-- root root` | 0 | Not populated | no | no |
| `/sys/class/power_supply/battery/time_to_full_now` | `-rw-r--r-- system system` | 0 | Not populated | no | no |
| `/sys/class/power_supply/battery/charge_term_current`, `charge_type`, `technology`, `model_name` | read-only | 0 / Fast / Li-poly / O10U_7550mah_90w | Metadata | no | no |
| `/sys/class/power_supply/battery/uevent`, `present`, `type` | read-only | 1 / Battery | Metadata | no | no |
| `/sys/class/power_supply/battery/power/`, `wakeup29/` | dirs | n/a | sysfs bookkeeping | no | no |
| `/sys/class/power_supply/usb/current_now` | `-r--r--r-- root root` | 456000 | USB input current (uA) | no | yes (input side) |
| `/sys/class/power_supply/usb/voltage_now` | `-r--r--r-- root root` | 4894000 | Bus voltage | no | no |
| `/sys/class/power_supply/usb/online`, `present`, `type` | read | 1 / 1 / USB | Plug state | yes (port uses usb_online via thermal_message) | yes (gate) |
| `/sys/class/power_supply/usb/voltage_max` | read | 4894000 | Max | no | no |
| `/sys/class/power_supply/wireless/current_now`, `voltage_now`, `online`, `temp` | read | -151000? / 4113 / 0 / no data | Wireless path, idle | no | no |
| `/sys/class/power_supply/ucsi-...ucsi1/current_max`, `current_now`, `voltage_now`, `usb_type` | read | 3000000 / 0 / 5000000 / [C] PD PD_PPS | PD source ucsi, idle current 0 | no | no |
| `/sys/class/xm_power/fg_master/average_current`, `avercurrent` | `-r--r----- system/root` | 67 | Averaged current, sign opposite to current_now (positive while charging) | no | yes (averaged) |
| `/sys/class/xm_power/fg_master/rm`, `qmax`, `rsoc`, `soh`, `vbatt`, `pack_vbat`, `temp` | read | rm 4625000, qmax 6936, rsoc 76, soh 92, vbatt 4134, temp 328 | Gauge state | no | yes |
| `/sys/class/xm_power/fg_master/max_dsg_current`, `ibatt`, `cutoff_vol`, `min_voltage` | read | -5441, -90000, 3050, 0 | Gauge limits | no | no |
| `/sys/class/xm_power/fg_master/cyclecount`, `first_usage_date`, `design_capacity` | read | 324, 20251002, 7550000 | Metadata | no | no |
| `/sys/class/oplus_chg/battery/battery_temp`, `battery_rm`, `battery_fcc`, `battery_soh`, `battery_qmax`, `design_capacity` | read | 328 / 4625 / 6111 / 92 / 6936 / 7550 | Oplus mirrors of the gauge | no | yes |
| `/sys/class/oplus_chg/battery/chip_soc` | read | 76 | Chip SOC | no | yes |
| `/sys/class/oplus_chg/battery/gauge_vbat` | read | 4128 | Gauge voltage | no | yes |
| `/sys/class/oplus_chg/battery/battery_cc` | read | 324 | Cycle count (ColorOS) | no | no |
| `/sys/class/oplus_chg/battery/battery_notify_code` | `-rw-rw-rw-` | 0 | Notification code | no | no |
| `/sys/class/oplus_chg/battery/bcc_exception` | `--w--w----` | write-only (Permission denied on read) | Not readable | no | no |
| `/sys/class/oplus_chg/battery/chg_path` | `--w--w----` | write-only | Charge-path select (write) | yes, but do not write | no |
| `/sys/class/oplus_chg/battery/bcc_current` | `-rw-rw-r--` | 0 | BCC current | Policy | no |
| `/sys/class/oplus_chg/battery/battery_type` | read | graphite | Chemistry | no | no |
| `/sys/class/oplus_chg/battery/rechg_soc` | read | 0,0 | Recharge SOC | Policy | no |

### 4. Charge-current node the engine writes

Corrected 2026-12-19 (the first read of this section was wrong): every shipped `sic` rule votes the device
`thermal_fcc_override`, which `thermald-devices.conf` defines as `path:/sys/class/xm_power/charger/charger_thermal/wired_chg_curr`
(`def_target 22000000`, `select_higher 0`). It is a plain sysfs `File` actuator without `max_state`, so the PID output is written
in uA, unclamped (10,600,000 uA at capture). The `battery` cooling device (cooling_device36, 0..16) is a separate device that the
monitor rules vote screen-encoded levels on. Whether `wired_chg_curr` takes effect was not measured on the phone.

### 5. Node that gives instantaneous battery current

- `/sys/class/power_supply/battery/current_now` (uA, world-writable mode but system-owned; readable). Sign: negative while charging (-316000 at status=Charging). Convention is inverted from Linux default. Verify the sign when unplugged before using it for drain.
- mi_thermald reads it in `main.c:419` and `sensors_extended.c:519-523` (scaled by 1/100000).
- Alternates: `xm_power/fg_master/ibatt` (uA, negative while charging), `qcom-battery/pmic_ibat` (mA, -68), `oplus_chg/battery/normal_current_now` (reads 0, unusable).

### 6. Rust port usage (grep of crates/ and deploy/)

| Path fragment | Used by engine | Should use? |
|---|---|---|
| `/sys/class/power_supply/battery/temp` | yes: `thermal-sysfs/src/sensors.rs:56,172-173`, `thermal-engine/src/scene.rs:178` | Keep. Read-only battery sensor. |
| `/sys/class/power_supply/usb/type` | rc wait only: `deploy/android.hardware.thermal-service.qti.rc:3,6` | Keep. Boot ordering. |
| `/sys/class/thermal/thermal_message/usb_online` | yes: `thermal-engine/src/scene.rs:123`; drives SIC gate `lib.rs:249` | Keep. It is a thermal_message mirror, not `power_supply/usb/online`. Consider reading `power_supply/usb/online` directly so it does not depend on an upstream writer. |
| `/sys/class/thermal/thermal_message/charger_temp` | yes: `scene.rs:133` (0..8 degC level) | Keep, it feeds the SIC headroom (`algo_sic.rs:45`). |
| `/sys/class/thermal/cooling_device*/cur_state` (battery cdev) | yes, via `write_level` `devices.rs:274-298`, SIC path `algo_sic.rs:107-130` | Keep for the cdev, but fix the uA-vs-state clamp (see section 4). |
| `/sys/class/xm_power/charger/charger_thermal/wired_chg_curr` | no (not in crates or deploy) | Should consider: true uA wired cap. Test writes on device first. |
| `/sys/class/power_supply/battery/current_now` | no | Should use for overnight drain and SIC telemetry (mi_thermald reads it, `main.c:419`). |
| `/sys/class/power_supply/battery/capacity`, `status`, `voltage_now`, `charge_counter` | no | Optional for drain logging. |
| `oplus_chg/battery/mmi_charging_enable`, `cool_down` | no | Do not write. Read-only observation only. |
| `thermal_fcc_override` (name only) | no | Not a sysfs path on this phone. mi_thermald uses it as a device-name key for a usb monitor thread (`devices.c:736`). Not present under /sys (no cooling device type matches). |

### 7. Notes and gaps

- No node named `thermal_fcc_override` exists on this phone. The only charge-related cooling device is `cooling_device36` (type `battery`).
- `oplus_chg/battery/normal_current_now` reads 0 and is not a current source.
- `battery/current_now` and `fg_master/ibatt` have opposite signs to `fg_master/avercurrent`. Pick one convention before logging.
- Not captured: unplugged discharge values (drain), and the `cur_state` behaviour under SIC load.
- Permission-denied nodes (not read): `oplus_chg/battery/bcc_exception`, `chg_path`, `common/battlog_push_config`, `common/sili_ic_alg_cfg`, `common/boost_disable_auto_mode`, `wireless/bt_info`, `ut_test/current_fcc` (root-readable, 500000, debug node).
- smart_chg, smart_batt, smart_night (`system` group, mode 660) not read.
- Total files: power_supply about 65 across 4 supplies, oplus_chg about 230 across 5 dirs, xm_power about 150 across 9 dirs, qcom-battery 33.

---

## K-18: display/backlight and radio power controls (POCO F7, SM8735)

Read-only inventory. Device `6fdc2e3a`, reads run as root via `su` (context `u:r:ksu:s0`). Nothing was written, toggled or changed.

### 1. Display / backlight

| Path | Mode owner | SELinux label | Value (observed) | Controls | Who can do it |
|---|---|---|---|---|---|
| `/sys/class/backlight/panel0-backlight` (symlink to `/sys/devices/platform/soc/ae00000.qcom,mdss_mdp/backlight/panel0-backlight`) | link | sysfs | n/a | panel backlight device | sysfs |
| `.../panel0-backlight/brightness` | `-rw-r--r-- system system` | `vendor_sysfs_graphics` | `0` | DSI backlight level | sysfs, but only if SELinux allows the writer |
| `.../panel0-backlight/max_brightness` | `-r--r--r-- system system` | `vendor_sysfs_graphics` | `16383` | upper bound | sysfs |
| `.../panel0-backlight/actual_brightness` | `-r--r--r-- root root` | `vendor_sysfs_graphics` | `0` | read-back of applied level | sysfs |
| `.../panel0-backlight/bl_power` | `-rw-r--r-- root root` | `vendor_sysfs_graphics` | `4` (FB_BLANK_POWERDOWN) | panel blank/unblank | sysfs |
| `.../panel0-backlight/type` | `-r--r--r-- root root` | `vendor_sysfs_graphics` | `raw` | backlight type | read only |
| `/sys/class/drm/card0-DSI-1/{enabled,status,dpms,modes}` | `root` | sysfs | `enabled`, `connected`, `Off` (dpms), modes 1280x2772 at 120/90/60/30 Hz vid | panel connector state | read only here |
| `/sys/class/oplus_display` | - | - | does not exist | - | - |
| `/sys/kernel/oplus_display` | - | - | does not exist | - | - |

Notes:
- The `brightness` value of `0` with `bl_power=4` means the panel is blanked at the moment of the read. Screen was off (`WifiDeviceStateChangeManager mLastScreenOn: false`, NFC `OFF_LOCKED`).
- ColorOS display tuning (OTI idle, nit limits) is not in this area. See the existing memory note on the VRR idle nit limit.
- `vendor_file_contexts` labels `/sys/devices/.../mdss_mdp/.../leds/lcd-backlight` as `vendor_sysfs_graphics`. The backlight is written by the display HAL or SurfaceFlinger path, not by thermal code.

### 2. Wi-Fi

| Path or command | Mode owner | Label | Value | Controls | Who can do it |
|---|---|---|---|---|---|
| `/sys/class/rfkill/rfkill1` (name `phy0`, type `wlan`) | sysfs | sysfs | `state=1 soft=0 hard=0` | Wi-Fi rfkill | sysfs, or system_server via rfkill |
| `/sys/kernel/icnss` -> `wcn7750` | root | sysfs | `hw_trc_override`, `qdss_*` (write-only) | WCN7750 firmware trace / recovery | root only, not a power switch |
| `/sys/kernel/shutdown_wlan/shutdown` | `-rw-rw---- root root` | sysfs | not read | triggers WLAN shutdown | root or group root only |
| `/sys/class/net/wlan0` | link | sysfs | exists | netdev | n/a |
| `/sys/module/wlan`, `/sys/module/cnss*` | - | - | not present | - | - |
| `dumpsys wifi` | - | binder | `WifiState 1` (enabled), `WifiStateUser 0`, `ScanAlwaysAvailable false`, `AirplaneModeOn false`, `WifiStateBt false`, `Current wifi mode: EnabledState`, one SoftAp config (`POCO F7 442c`, auto-shutdown on) | Wi-Fi framework state | binder into system_server |
| `settings get global wifi_scan_always_enabled` | - | settings DB | `0` | scanning while Wi-Fi off | system_server |
| `settings get global wifi_wakeup_enabled` | - | settings DB | `0` | Wi-Fi wakeup on scan results | system_server |
| `cmd wifi set-wifi-enabled enabled\|disabled` | - | binder shell | help only, not run | turns Wi-Fi on/off | system_server (binder) |
| `cmd wifi set-scan-always-available enabled\|disabled` | - | binder shell | help only, not run | scan-always setting | system_server (binder) |

Vendor services running: `vendor.wifi_hal_legacy`, `oplus_wifi_aidl_service`, `wificond`, `wifidisplayhalservice`.

### 3. Bluetooth

| Path or command | Mode owner | Label | Value | Controls | Who can do it |
|---|---|---|---|---|---|
| `/sys/class/rfkill/rfkill0` (name `bt_power`, type `bluetooth`) | sysfs | sysfs | `state=0 soft=1 hard=0` | BT rfkill. `soft=1` means blocked in software; `state=0` means off | sysfs, or BT stack via rfkill |
| `/sys/devices/platform/soc/soc:bt_tuna/extldo` | `-rw-rw---- bluetooth net_bt` | sysfs | not read | external LDO for BT | group bluetooth, net_bt |
| `/sys/module/bluetooth/parameters/{disable_ertm,disable_esco,enable_ecred}` | `-rw-r--r-- root root` | sysfs | not read | kernel BT options | root |
| `dumpsys bluetooth_manager` | - | binder | `State: ON`, `mEnable:true`, `mEnableExternal:true`, `Inner app: com.android.bluetooth`, BLE scan always on | adapter state | binder into the BT app |
| `settings get global ble_scan_always_enabled` | - | settings DB | `1` | BLE scanning while BT is off | system_server |
| `cmd bluetooth_manager disable` | - | binder shell | help only, not run | disables BT | binder (BluetoothManagerService) |
| `cmd bluetooth_manager enableBle` / `disableBle` | - | binder shell | help only | BLE-only mode | binder |

Vendor service: `vendor.bluetooth-aidl-qti` is running.

### 4. Mobile data and modem

| Path or command | Mode owner | Label | Value | Controls | Who can do it |
|---|---|---|---|---|---|
| `settings get global mobile_data` | - | settings DB | `0` | legacy mobile data flag; not authoritative on modern Android | system_server (telephony) |
| `settings get global preferred_network_mode` | - | settings DB | `26,26` | preferred RAT (NR/LTE/etc.) | system_server |
| `dumpsys telephony.registry` | - | binder | Service: CS and PS both IN_SERVICE on NR_SA (Jio True5G, band 78) and LTE (airtel, band 5). PS on IWLAN also listed. `mDataConnectionState=-1` on both SIMs. | registration state | binder |
| `svc data enable\|disable` | - | shell | exists on this build (`usage: svc data [enable\|disable]`). Not run. | mobile data on/off | system_server (binder) |
| `cmd connectivity airplane-mode enable\|disable` | - | shell | exists. Not run. `airplane-mode` (get) shows `AirplaneModeOn false`. | airplane mode (cuts radios) | system_server (binder) |
| `/sys/class/remoteproc/remoteproc{0..3}` (`adsp`, `cdsp`, `mss`, `wpss`) | `root` | sysfs | all `running` | modem (mss) and other DSP subsystems state | sysfs, root only |
| `/sys/bus/msm_subsys` | - | - | not present on this kernel | - | - |
| `/sys/class/remoteproc/remoteproc2` (mss, modem) | - | sysfs | `running` | modem firmware state | sysfs, root only |

Modem firmware partitions are mounted as `dev.mnt.*.modem_firmware` (sde8).

### 5. NFC and GNSS

| Path or command | Value | Controls | Who can do it |
|---|---|---|---|
| `dumpsys nfc` | `mState=off`, `mAlwaysOnState=off`, `mIsAlwaysOnSupported=true`, `mPowerSavingState=1`, `vendor.nfc_hal_service` running | NFC power | binder |
| `svc nfc enable\|disable` | exists in `svc` help (not run) | NFC on/off | system_server |
| `settings get secure location_mode` | `3` (high accuracy) | GNSS location mode | system_server |
| `settings get global location_mode` | `null` (not set in global) | - | - |

### 6. Can mi_thermald (SELinux domain) do these?

- Sysfs nodes (backlight brightness, rfkill state, remoteproc state) need an explicit SELinux allow for the mi_thermald domain. This was not verified. `vendor_sepolicy.cil` mentions mi_thermald 103 times, but my filtered grep failed (escape error), so the allow rules were not confirmed.
- Radio on/off (Wi-Fi, BT, mobile data, airplane, NFC) is a framework action. It goes through system_server or the BT app via binder. A vendor daemon cannot do it by sysfs without the framework noticing.

### 7. Rust port: grep results

Search in `Nish-thermalizer\crates` for `backlight|brightness|wifi|wlan|rfkill|bluetooth|radio|airplane|mobile_data`:

- `thermal-types/src/lib.rs:27` `Wifi = 14` (thermal-zone/sensor type enum). Not a control path.
- `thermal-types/src/lib.rs:52` `14 => Self::Wifi` (mapping). Not a control path.
- `thermal-types/src/lib.rs:107` `Wifi = 11` (cooling-device enum). Not a control path.
- `thermal-types/src/lib.rs:127` `11 => Some(Self::Wifi)` (mapping). Not a control path.
- No backlight, brightness, rfkill, airplane or mobile-data control is used by the engine. Answer: "no" for every control here. The `Wifi` enum values are only type IDs for cooling and sensor zones.

### 8. Answer: how to turn Wi-Fi, BT and mobile data off at night

Each of these is done by the framework. Thermal code cannot do it through sysfs in any way that is verified here.

- Wi-Fi: `cmd wifi set-wifi-enabled disabled` (system_server, binder). Scan-always is controlled by `wifi_scan_always_enabled`, which is `0`.
- Bluetooth: `cmd bluetooth_manager disable` (BluetoothManagerService / com.android.bluetooth). BLE scan-always is `ble_scan_always_enabled=1`, so BLE will keep scanning unless that is also set to 0.
- Mobile data: `svc data disable` (system_server telephony). Airplane mode `cmd connectivity airplane-mode enable` turns off all radios at once.
- Sysfs rfkill (`rfkill0` for BT, `rfkill1` for Wi-Fi) is a possible path, but it belongs to the BT and Wi-Fi stacks. It is not a clean off switch for a thermal daemon.

Summary: all three need binder into system_server or the BT app. None is a vendor-daemon sysfs write that is verified safe.
