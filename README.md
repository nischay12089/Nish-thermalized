# Nish-thermalized

A Rust replacement for the thermal stack of a Qualcomm phone running ColorOS 17.
One daemon, installed as `android.hardware.thermal-service.qti`, takes over three stock programs:

| Stock program | What it did | What replaces it |
|---|---|---|
| `android.hardware.thermal-service.qti` | AIDL `IThermal` HAL | `thermal-aidl` |
| `mi_thermald` | scenario-driven throttling and charge-current control | `thermal-engine` + `thermal-sysfs` |
| `thermal-engine-v2` | Qualcomm userspace thermal engine | the same rules, run by `thermal-engine` |

Nothing is hard-coded except the stock HAL's per-sensor severity table. Every threshold, algorithm choice
and sensor mapping is read at start-up from the device's own `thermal-*.conf` files.

## What it does

- **IThermal HAL.** `getCurrentTemperatures`, `getTemperatureThresholds`, `getCurrentCoolingDevices` and
  the two callback registrations, with the same cooling-device types and severity tables as the stock QTI HAL.
- **Config loading.** The files are AES-128-CBC encrypted (key and IV are both `thermalopenssl.h`).
  The region map (`thermal-map.conf`, `thermal-map-global.conf`, `thermal-map-india.conf`) is picked from
  `ro.boot.hwversion` through `thermal-region-map.conf`, exactly like mi_thermald's `parse_thermal_map`.
- **Scenario switching.** ColorOS state (foreground app, power mode, charger, screen) selects an `sconfig`.
  The `[sconfig:file]` map picks the profile file, with fallback to the global-mode file and then
  `thermal-backup.conf`.
- **Full clocks with the screen on.** Outside battery saver (and unless PifManager forces a profile) the per-app
  profile still loads, but its CPU/GPU rules (cpuN caps, cpu-cluster cooling, core pause, gpu) are dropped and a
  built-in ladder (`heat.rs`) owns them: no cap below 45 degC skin; at 45 and 48 degC only the top frequency steps
  go (most power and heat for the least speed); from 51 degC a step every 2 degC to the stock floor at 59 degC.
  The profile's charge-current, brightness, modem and other rules stay.
- **Rules.**
  - `monitor`: per-tier `trig`/`clr` hysteresis votes a device level.
  - `ss`: steps CPU frequency levels one per tick, gated by `cpu_nolimit_temp`.
  - `sic`: incremental 3-tap PID on the charge current (`thermal_fcc_override`, mA to µA), active only while
    `thermal_message/usb_online` is set, with a charger-temperature and screen headroom offset.
    It is the only charge limit where a profile has it (the screen-on `battery` level rule is dropped), and the cap is sent
    again when the driver loses it on a replug. See [docs/HYPEROS_RE.md §11](docs/HYPEROS_RE.md).
- **Device arbitration.** Every rule votes; the highest vote wins for `select_higher` devices, otherwise the
  lowest. Writes happen only on change. Includes `cpu_limits`, hotplug, screen-state encoding for the charging
  devices, boost (`thermal_message/boost`) and dynamic TTJ (`thermal_message/dynamic_tj`).
- **Virtual sensors.** Weighted sums with compensation. The polling period is itself a device that
  `[MONITOR-SENSOR0]` rules vote on. ColorOS horae's shell temperature is reported as a separate sensor only.
- **Screen-off idle.** Screen off and unplugged for 60 s: the loop polls at most every 15 s (normal again from 39 degC skin),
  cpu2-7 are paused (little cluster only) and cpu0 is capped; screen on or charger in undoes it at once (inotify).

See [ARCHITECTURE.md](ARCHITECTURE.md) for the crate layout and data flow, [docs/MI_THERMALD_MAPPING.md](docs/MI_THERMALD_MAPPING.md)
for every mi_thermald function and its Rust counterpart, and [docs/KERNEL_NODES.md](docs/KERNEL_NODES.md) for the phone's CPU, GPU,
thermal, battery and radio nodes.

## Sensor detection

Every threshold below is compared against a temperature the daemon builds from the kernel's thermal zones.

**Skin temperature (`VIRTUAL-SENSOR0`).** The profiles' own sensor definition is a weighted sum of seven zones, read by
zone type name from `/sys/class/thermal`:

| zone | weight | note |
|---|---:|---|
| `quiet_therm` | +0.715 | largest weight |
| `pa_therm0` | +0.424 | |
| `battery` | +0.242 | |
| `wifi_therm` | +0.222 | |
| `pa_therm1` | -0.165 | negative: a hotter reading lowers the result |
| `charger_therm` | -0.228 | negative |
| `cpu_therm` | -0.268 | negative |

`skin = sum(weight x temp) / 1000 + 1.034 degC + board_sensor_temp_comp`, where the compensation is the config's constant plus
the offset ColorOS writes to `thermal_message/board_sensor_temp_comp`. The weights add up to 0.942, not 1, which the
constant compensates. The sensor is refreshed every 1000 ms by default; `[MONITOR-SENSOR0]` votes shorter or longer
periods per tier. The last three samples are kept because the charge PID needs them.

Invalid readings are handled like mi_thermald: a zone at or below -200 degC (a disconnected RF thermistor reports
-273 degC) is dropped, and a reading of -40, 0 or 125 degC is read a second time before it is used.

**Other sensors the rules use.**

* `BAT_SOC`: `/sys/class/power_supply/battery/capacity`, polled at the profile's polling period (100 % if unreadable, like mi_thermald). The battery-current-limit
  rules cap CPU clusters or hotplug cores when charge is very low.
* `TEMP_AWARE`: `/sys/class/power_debug/temp_aware`, polled every 10 s; drives the temperature-aware limit rules.
* `flash_therm`: a plain zone, read directly. In the normal profile it votes `temp_state` at 60 degC and 65 degC.
* Not temperatures but inputs to the engine: `thermal_message/usb_online` (selects the charge profile),
  `screen_state`, `charger_temp` (0-8 level that raises or lowers the charge-current headroom) and `cpu_nolimit_temp`
  (below it `ss` does not cap).

Rules per sensor across all 46 shipped profiles:

| sensor | rules using it |
|---|---|
| `VIRTUAL-SENSOR0` | 435 monitor, 20 sic, 225 ss |
| `flash_therm` | 45 monitor |
| `BAT_SOC` | 44 monitor |
| `TEMP_AWARE` | 3 monitor |

## Thermal profiles (sconfig) and CPU thresholds

`sconfig` is the scenario id the engine writes to `/sys/class/thermal/thermal_message/sconfig`. It is resolved through
the region map (`thermal-map-india.conf` on the tested device) to one profile file. The table lists every id whose
profile ships on the device; the other ids in the map name regional, unfold or demo files that are not installed and
fall back to the global-mode profile. Which scenario is picked comes from `scene.rs`: a benchmark app selects
`nolimits`, Genshin selects `yuanshen`, other games `mgame`/`tgame`, camera, video, navigation and calls their own
profile, the charger with the screen off selects `charge`, and everything else is `normal`; the ColorOS power mode
swaps in the `per-` (high performance) or `hp-` (low power) variants.

**How the CPU rule works.** The four clusters (`cpu0` efficiency, `cpu2` and `cpu5` performance, `cpu7` prime) each have an
`ss` rule with a ladder of trigger temperatures, each paired with a lower release (`clr`) and a frequency cap. When the
skin temperature crosses a rung the cap steps down one frequency level per 2 s tick, never jumping straight to the
target; when it falls below the release temperature the cap steps back up, and below the first rung the cluster returns to
its default maximum (`cpu0` 2016, `cpu2` 3014, `cpu5` 2803, `cpu7` 3206 MHz on the tested device). When a scenario
switches, the cap fast-forwards to the new profile's value at once.

Each cell reads `first rung -> last rung: first cap -> last cap in MHz (number of rungs)`:

| sconfig | scenario | cpu0 | cpu2 | cpu5 | cpu7 |
|---:|---|---|---|---|---|
| 0 | normal | 30→48 °C: 1786→1075 (7) | 25→50 °C: 2707→787 (17) | 25→50 °C: 2707→480 (17) | 25→48 °C: 2746→787 (15) |
| 1 | huanji | 25→42.5 °C: 1190→614 (2) | 15→42.5 °C: 2074→787 (9) | 15→42.5 °C: 2208→634 (9) | 15→42.5 °C: 2400→787 (9) |
| 5 | phone | 45→48 °C: 1517→1190 (2) | 15→41 °C: 1517→634 (3) | 15→41 °C: 1517→634 (3) | 15→41 °C: 1478→634 (3) |
| 6 | nolimits | no cap | 51→51 °C: 480→480 (1) | 51→51 °C: 480→480 (1) | 51→51 °C: 480→480 (1) |
| 7 | class0 | 40→48 °C: 1786→1190 (3) | 25→48 °C: 2707→787 (11) | 25→48 °C: 2707→787 (11) | 25→50 °C: 2746→787 (11) |
| 9 | arvr | 45→45 °C: 1517→1517 (1) | 37→52 °C: 1517→634 (2) | 37→52 °C: 1517→634 (2) | 37→52 °C: 1786→634 (2) |
| 10 | navigation | 39→45 °C: 1517→1190 (4) | 25→45 °C: 2074→634 (7) | 25→45 °C: 2074→634 (7) | 25→45 °C: 2054→634 (7) |
| 11 | video | 30→48 °C: 1786→1190 (7) | 25→48 °C: 2707→787 (16) | 25→48 °C: 2707→787 (16) | 15→48 °C: 2746→634 (16) |
| 14 | videochat | 30→48 °C: 1786→1190 (7) | 25→45 °C: 2074→634 (12) | 25→45 °C: 2074→634 (12) | 25→48 °C: 2054→634 (13) |
| 15 | camera | 40→48 °C: 1402→1190 (2) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2957→787 (6) |
| 16 | 4k | 40→48 °C: 1286→1190 (2) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2707→634 (6) | 15→48 °C: 3053→787 (6) |
| 17 | 4k | 40→48 °C: 1286→1190 (2) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2707→634 (6) | 15→48 °C: 3053→787 (6) |
| 18 | tgame | 45→48 °C: 1517→1075 (2) | 43.5→48 °C: 2208→634 (7) | 43.5→48 °C: 2208→634 (7) | 43.5→48 °C: 2400→634 (7) |
| 19 | mgame | 43→46 °C: 1517→1075 (2) | 36→46 °C: 2208→634 (7) | 36→46 °C: 2323→634 (7) | 36→46 °C: 2400→787 (7) |
| 20 | yuanshen | 45→48 °C: 1517→1075 (2) | 48→48 °C: 634→634 (1) | 48→48 °C: 634→634 (1) | 48→48 °C: 634→634 (1) |
| 25 | xingtie | 45→48 °C: 1517→1075 (2) | 50→50 °C: 634→634 (1) | 50→50 °C: 634→634 (1) | 50→50 °C: 634→634 (1) |
| 26 | highfps | 40→48 °C: 1517→1190 (2) | 25→46 °C: 2323→941 (8) | 25→46 °C: 2323→941 (8) | 15→48 °C: 2054→480 (11) |
| 27 | charge | 40→48 °C: 1786→1075 (3) | 25→50 °C: 2707→787 (13) | 25→50 °C: 2707→480 (13) | 25→48 °C: 2746→787 (11) |
| 50 | per-normal | 30→48 °C: 1786→1190 (6) | 30→50 °C: 2438→634 (15) | 30→50 °C: 2323→634 (15) | 30→50 °C: 2515→634 (15) |
| 57 | per-class0 | 45→48 °C: 1517→1190 (2) | 37→50 °C: 1632→634 (10) | 37→50 °C: 1632→634 (10) | 37→50 °C: 1786→634 (10) |
| 61 | per-video | 30→48 °C: 1786→1190 (6) | 30→50 °C: 2438→634 (16) | 30→50 °C: 2323→634 (16) | 30→50 °C: 2515→634 (16) |
| 76 | highfps | 40→48 °C: 1517→1190 (2) | 25→46 °C: 2323→941 (8) | 25→46 °C: 2323→941 (8) | 15→48 °C: 2054→480 (11) |
| 500 | hp-normal | 30→46 °C: 1786→365 (7) | 25→46 °C: 2323→480 (13) | 25→46 °C: 2323→480 (13) | 25→46 °C: 2170→480 (13) |
| 501 | hp-mgame | 43→46 °C: 1402→365 (2) | 36→46 °C: 2074→480 (7) | 36→46 °C: 2208→480 (7) | 36→46 °C: 2112→480 (7) |
| 700 | cgame | 15→46 °C: 1402→1075 (3) | 15→46 °C: 1920→787 (3) | 15→46 °C: 1824→787 (3) | 15→46 °C: 1786→787 (3) |
| 701 | cclassvideo | 45→48 °C: 1517→1190 (2) | 25→50 °C: 2323→634 (10) | 25→50 °C: 2323→634 (10) | 25→50 °C: 2112→634 (10) |
| 703 | recharge | 15→48 °C: 1402→1075 (6) | 15→50 °C: 1402→787 (7) | 15→50 °C: 1402→480 (7) | 15→48 °C: 1363→787 (7) |
| 900 | demo-normal | 40→48 °C: 1786→1075 (3) | 25→50 °C: 2707→787 (13) | 25→50 °C: 2707→480 (13) | 25→48 °C: 2746→787 (11) |
| 901 | demo-huanji | 25→42.5 °C: 1190→614 (2) | 15→42.5 °C: 2074→787 (9) | 15→42.5 °C: 2208→634 (9) | 15→42.5 °C: 2400→787 (9) |
| 905 | demo-phone | 45→48 °C: 1517→1190 (2) | 15→41 °C: 1517→634 (3) | 15→41 °C: 1517→634 (3) | 15→41 °C: 1478→634 (3) |
| 906 | demo-nolimits | no cap | 51→51 °C: 480→480 (1) | 51→51 °C: 480→480 (1) | 51→51 °C: 480→480 (1) |
| 907 | demo-class0 | 40→48 °C: 1786→1190 (3) | 25→48 °C: 2707→787 (11) | 25→48 °C: 2707→787 (11) | 25→50 °C: 2746→787 (11) |
| 909 | demo-arvr | 45→45 °C: 1517→1517 (1) | 37→52 °C: 1517→634 (2) | 37→52 °C: 1517→634 (2) | 37→52 °C: 1786→634 (2) |
| 910 | demo-navigation | 39→45 °C: 1517→1190 (4) | 25→45 °C: 2074→634 (7) | 25→45 °C: 2074→634 (7) | 25→45 °C: 2054→634 (7) |
| 911 | demo-video | 40→48 °C: 1786→1190 (3) | 25→48 °C: 2707→787 (12) | 25→48 °C: 2707→787 (12) | 15→48 °C: 2746→634 (12) |
| 914 | demo-videochat | 40→48 °C: 1786→1190 (3) | 25→45 °C: 2074→634 (7) | 25→45 °C: 2074→634 (7) | 25→48 °C: 2112→634 (8) |
| 915 | demo-camera | 40→48 °C: 1402→1190 (2) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2957→787 (6) |
| 916 | demo-4k | 40→48 °C: 1286→1190 (2) | 15→48 °C: 2707→634 (6) | 15→48 °C: 2707→634 (6) | 15→48 °C: 3053→787 (6) |
| 918 | demo-tgame | 45→48 °C: 1517→1075 (2) | 43.5→48 °C: 2208→634 (7) | 43.5→48 °C: 2208→634 (7) | 43.5→48 °C: 2400→634 (7) |
| 919 | demo-mgame | 43→46 °C: 1517→1075 (2) | 36→46 °C: 2208→634 (7) | 36→46 °C: 2323→634 (7) | 36→46 °C: 2400→787 (7) |
| 926 | demo-highfps | 40→48 °C: 1517→1190 (2) | 25→46 °C: 2323→941 (8) | 25→46 °C: 2323→941 (8) | 15→48 °C: 2054→480 (11) |
| 950 | demo-per-normal | 45→48 °C: 1517→1190 (2) | 37→50 °C: 2074→634 (10) | 37→50 °C: 2074→634 (10) | 37→50 °C: 2054→634 (10) |
| 957 | demo-per-class0 | 45→48 °C: 1517→1190 (2) | 37→50 °C: 1632→634 (10) | 37→50 °C: 1632→634 (10) | 37→50 °C: 1786→634 (10) |
| 961 | demo-per-video | 45→48 °C: 1517→1190 (2) | 35→50 °C: 1728→634 (11) | 35→50 °C: 1728→634 (11) | 35→50 °C: 1786→634 (11) |
| 1400 | demo-hp-normal | 40→46 °C: 1632→365 (3) | 25→46 °C: 2323→480 (8) | 25→46 °C: 2323→480 (8) | 25→46 °C: 2170→480 (8) |
| 1401 | demo-hp-mgame | 43→46 °C: 1402→365 (2) | 36→46 °C: 2074→480 (7) | 36→46 °C: 2208→480 (7) | 36→46 °C: 2112→480 (7) |

**What the scenarios do differently**

* `normal` and `charge`: the baseline. The clusters start capping at 25 degC skin and take up to 17 small steps down to
  787 MHz (480 MHz for `cpu5`) by 50 degC; `cpu0` only starts at 30 degC (40 degC while charging).
* `class0`: same ladder as `normal`, `cpu0` starts later (40 degC).
* `video`: the `normal` ladder, except the prime core starts at 15 degC and ends at 634 MHz.
* `camera`: capping starts at 15 degC on the three big clusters but has only 6 rungs, floors 634-787 MHz; `cpu0` caps at
  1402 MHz from 40 degC.
* `mgame`/`tgame`: sustained gaming is allowed to run hot. Capping starts at 36 degC (`mgame`) or 43.5 degC (`tgame`) and
  ends at 46-48 degC with only 7 rungs, floors 634-787 MHz.
* `yuanshen`: a cliff instead of a ladder. The big clusters stay uncapped until 48 degC, then drop to 634 MHz in one step;
  `cpu0` caps at 45 degC.
* `nolimits` (benchmarks): no `cpu0` cap, and the other clusters drop to 480 MHz only at 51 degC.
* `huanji`: the strictest ladder. Capping starts at 15 degC (25 degC for `cpu0`) and ends at 42.5 degC.
* `phone`/`arvr`: few rungs with large steps, 1517 MHz first cap and 634 MHz at the end.

Every rule of every profile (sensor, device, trigger range, targets, polling) is in
[docs/SCONFIGS.md](docs/SCONFIGS.md), generated from the decrypted configs. Hysteresis (`clr`) and the intermediate
tiers stay in the config files.

## ColorOS mapping

[docs/COLOROS_MAPPING.md](docs/COLOROS_MAPPING.md) maps every interface `mi_thermald` uses on HyperOS (scenario
switching, `thermal_message` nodes, actuators, client sockets, charging, brightness, SELinux) to its ColorOS 17
counterpart, with what is done, what is only code, and what is not ported.

### scene.json (foreground app -> sconfig)

The app lists live in `deploy/scene.json`, not in the code. Install it as `/vendor/etc/scene.json` (label
`u:object_r:vendor_configs_file:s0`, mode 0644, like the other `/vendor/etc` configs). The binary carries a copy of the
same file, so a missing or broken file never leaves the engine without a classifier.

```json
{
  "version": 1,
  "idle":        {"sconfig": 0, "performance": 50, "battery_saver": 500},
  "cold_charge": {"sconfig": 27, "below_dc": 150},
  "scenes": [
    {"name": "genshin", "sconfig": 19, "optimize": 20, "battery_saver": 501, "keywords": ["genshin", "hk4e"]},
    {"name": "video",   "sconfig": 11, "performance": 61, "packages": ["com.example.player"], "keywords": ["netflix"]}
  ]
}
```

- `scenes` are tried in order and the first match wins; nothing matching gives `idle`.
- `packages` match the whole package name (case-sensitive; a `:service` process suffix is ignored). `keywords` are
  lowercase substrings of the lowercased package. A scene needs at least one of them.
- `sconfig` is the plain sconfig id (the numbers in the sconfig table above). The optional `performance`, `optimize`
  (Game Turbo optimisation, always on) and `battery_saver` ids replace it in that state;
  priority is battery saver, then optimize, then performance.
- `cold_charge`: screen off, charger online and battery below `below_dc` (tenths of degC) gives that sconfig.
- Unknown keys (`name`, `_comment`) are ignored. The file must be under 1 MiB, `version` must be 1.
- The file is checked every scene refresh and re-read when its mtime changes, so an edit takes effect without a restart
  (change the mtime if you replace it with the same timestamp). An invalid edit is logged (`ignoring /vendor/etc/scene.json: ...`
  in logcat, tag `thermal_hal`) and the previous table stays; deleting the file returns to the built-in table.
- The built-in copy is `deploy/scene.json` at build time, so edit that file and rebuild to change the fallback.

## Layout

```
bins/thermal-service   entry point (--self-test, --dump-status)
crates/thermal-ffi     libc, property and logging bindings, libbinder_ndk link stub
crates/thermal-types   AIDL types, SconfigId, rule structs
crates/thermal-config  config decryption, region map, rule parser
crates/thermal-sysfs   sensors, DeviceManager, netlink uevents
crates/thermal-engine  algorithms, boost, ColorOS scene mapping, event loop
crates/thermal-aidl    NDK binder IThermal service
deploy/                init rc and VINTF manifest fragment
```

## Build

Requirements: Rust with the `aarch64-linux-android` target and the Android NDK.

```
rustup target add aarch64-linux-android
export ANDROID_NDK_CLANG=<ndk>/toolchains/llvm/prebuilt/<host>/bin/aarch64-linux-android35-clang
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$ANDROID_NDK_CLANG
cargo build --release --target aarch64-linux-android -p thermal-service
```

The binary is `thermal_service_qti` (rustc rejects dots in crate names). The linker path is machine specific, so
`.cargo/config.toml` only carries the page-size and build-id flags.

Host tests:

```
cargo test --workspace
THERMAL_CONFIG_DIR=<dir of decrypted thermal-*.conf> cargo test -p thermal-config
```

The second command runs the conformance test against real configs (every file parses with no dropped rule,
and every `hwversion` in the region map resolves). It is skipped when the variable is unset.

## Install

Install the binary as `/vendor/bin/hw/android.hardware.thermal-service.qti` and the rc from `deploy/` as
`/vendor/etc/init/android.hardware.thermal-service.qti.rc`.

- The rc keeps mi_thermald's triggers (`charger`, `boot`) and `group system`, and declares the four
  `thermal-engine-v2` client sockets (`thermal-send-client`, `thermal-recv-client`, `thermal-recv-passive-client`,
  `thermal-send-rule`).
- The service runs as `u:r:mi_thermald:s0`, so the binary needs the entrypoint label
  `u:object_r:mi_thermald_exec:s0`. Do not use `vendor_thermal-engine`: that domain may not register `IThermal`,
  and `system_server` then waits for the HAL forever (the phone stays on the boot logo).
- Stock policy only lets the camera HAL, perf HAL, `urcc` and `qt` services connect to `vendor_thermal-engine`.
  Append `deploy/thermal_clients_sepolicy.cil` to `/vendor/etc/selinux/vendor_sepolicy.cil` (init compiles it at boot)
  so they may connect to `mi_thermald` as well. Test-compile first: a CIL error stops the boot.
- Remove `mi_thermald`, `thermal-engine-v2` and their rc files, or two services will fight over the same nodes.
- Install `deploy/scene.json` as `/vendor/etc/scene.json` (see [scene.json](#scenejson-foreground-app---sconfig)); it is optional, the binary has a built-in copy.
- CPU caps come only from the profiles. ColorOS' URCC (`vendor.oplus.hardware.urcc-service`) otherwise caps every
  cluster on its own through `/sys/kernel/msm_performance/parameters/cpu_max_freq` (prime core held at 1.36-1.48 GHz
  under load). At `sys.boot_completed` the rc sets that node to each cluster's hardware max and makes it read-only;
  URCC is root without `dac_override`, so its writes are refused. The rc runs as `vendor_init`, which needs the
  `vendor_sysfs_msm_perf` rule in `thermal_clients_sepolicy.cil`. The values in the rc are SM8735's.
- `deploy/targetresourceconfigs.xml` replaces `/vendor/etc/perf/targetresourceconfigs.xml`: the stock file disables
  the L3 gold `min_freq` resource [0xD, 0x20] for every target while this chip's scroll boosts request it.

Check it on the device:

```
thermal_service_qti --self-test                    # one pass, then restores device defaults
dumpsys android.hardware.thermal.IThermal/default  # profile, rules, devices off default
```

## Status

Tested on one device (POCO F7, ColorOS 17, India region map): boots, serves `system_server`, loads the charge
profile with every rule active and throttles the charge current. Not yet verified: long-run behaviour under
sustained gaming load, `ss` frequency stepping on hardware, wireless-charging devices, and the boost path.

Known gaps: the uevent netlink socket is denied by the mi_thermald SELinux policy (the daemon polls instead),
and `/proc/oplus_power` is not readable from that domain, so ColorOS power-mode detection is partial.
Not ported: IPA branches, DFS report tracking, `thermal-boost.conf`.

This is a clean-room port driven by the device's configs and a decompile of mi_thermald; it ships no vendor
binaries or config files.
