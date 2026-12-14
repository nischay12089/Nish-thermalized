# Nish-thermalizer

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
- **Rules.**
  - `monitor`: per-tier `trig`/`clr` hysteresis votes a device level.
  - `ss`: steps CPU frequency levels one per tick, gated by `cpu_nolimit_temp`.
  - `sic`: incremental 3-tap PID on the charge current (`thermal_fcc_override`, mA to µA), active only while
    `thermal_message/usb_online` is set, with a charger-temperature and screen headroom offset.
- **Device arbitration.** Every rule votes; the highest vote wins for `select_higher` devices, otherwise the
  lowest. Writes happen only on change. Includes `cpu_limits`, hotplug, screen-state encoding for the charging
  devices, boost (`thermal_message/boost`) and dynamic TTJ (`thermal_message/dynamic_tj`).
- **Virtual sensors.** Weighted sums with compensation. The polling period is itself a device that
  `[MONITOR-SENSOR0]` rules vote on.

See [ARCHITECTURE.md](ARCHITECTURE.md) for the crate layout, data flow and the mapping to mi_thermald's sources.

## Thermal profiles (sconfig)

`sconfig` is the scenario id the engine writes to `/sys/class/thermal/thermal_message/sconfig`. It is resolved through
the region map (`thermal-map-india.conf` on the tested device) to one profile file. The table lists every id whose
profile ships on the device; the other ids in the map name regional, unfold or demo files that are not installed and
fall back to the global-mode profile.

How to read it: *CPU0 first cap* is the skin temperature where `cpu0` first drops below its default and the
frequency it drops to; *CPU7 floor* is the lowest frequency `ss` will force on the prime core; *battery max level*
is the highest `battery` charge-throttle level the `monitor` rule can vote; *charge current* is the `sic` limit from
the coolest to the hottest tier. All temperatures are the weighted virtual skin sensor (`VIRTUAL-SENSOR0`).

| sconfig | scenario | CPU0 first cap | CPU7 floor | battery max level | charge current |
|---:|---|---|---|---|---|
| 0 | normal | 30 °C → 1785 MHz | 787 MHz | 1514 | 15600→600 mA |
| 1 | huanji | 25 °C → 1190 MHz | 787 MHz | 1515 | - |
| 5 | phone | 45 °C → 1516 MHz | 633 MHz | 1515 | 10000→500 mA |
| 6 | nolimits | - | 480 MHz | - | 15600→600 mA |
| 7 | class0 | 40 °C → 1785 MHz | 787 MHz | 1414 | 15600→600 mA |
| 9 | arvr | 45 °C → 1516 MHz | 633 MHz | 1414 | 15600→600 mA |
| 10 | navigation | 39 °C → 1516 MHz | 633 MHz | 1515 | - |
| 11 | video | 30 °C → 1785 MHz | 633 MHz | 1414 | 15600→600 mA |
| 14 | videochat | 30 °C → 1785 MHz | 633 MHz | 1414 | 10000→500 mA |
| 15 | camera | 40 °C → 1401 MHz | 787 MHz | 1515 | - |
| 16 | 4k | 40 °C → 1286 MHz | 787 MHz | 1515 | - |
| 17 | 4k | 40 °C → 1286 MHz | 787 MHz | 1515 | - |
| 18 | tgame | 45 °C → 1516 MHz | 633 MHz | 1515 | 15600→600 mA |
| 19 | mgame | 43 °C → 1516 MHz | 787 MHz | 1515 | 15600→500 mA |
| 20 | yuanshen | 45 °C → 1516 MHz | 633 MHz | 1514 | 15600→600 mA |
| 25 | xingtie | 45 °C → 1516 MHz | 633 MHz | 1514 | 15600→600 mA |
| 26 | highfps | 40 °C → 1516 MHz | 480 MHz | 1515 | - |
| 27 | charge | 40 °C → 1785 MHz | 787 MHz | 1514 | 15600→600 mA |
| 50 | per-normal | 30 °C → 1785 MHz | 633 MHz | 1514 | 15600→600 mA |
| 57 | per-class0 | 45 °C → 1516 MHz | 633 MHz | 1414 | 15600→600 mA |
| 61 | per-video | 30 °C → 1785 MHz | 633 MHz | 1414 | 15600→600 mA |
| 76 | highfps | 40 °C → 1516 MHz | 480 MHz | 1515 | - |
| 500 | hp-normal | 30 °C → 1785 MHz | 480 MHz | 1500 | 15600→600 mA |
| 501 | hp-mgame | 43 °C → 1401 MHz | 480 MHz | 1514 | 15600→600 mA |
| 700 | cgame | 15 °C → 1401 MHz | 787 MHz | 1514 | 15600→600 mA |
| 701 | cclassvideo | 45 °C → 1516 MHz | 633 MHz | 1414 | 15600→600 mA |
| 703 | recharge | 15 °C → 1401 MHz | 787 MHz | 1514 | 15600→600 mA |
| 900 | demo-normal | 40 °C → 1785 MHz | 787 MHz | 1515 | - |
| 901 | demo-huanji | 25 °C → 1190 MHz | 787 MHz | 1515 | - |
| 905 | demo-phone | 45 °C → 1516 MHz | 633 MHz | 1515 | - |
| 906 | demo-nolimits | - | 480 MHz | 1515 | - |
| 907 | demo-class0 | 40 °C → 1785 MHz | 787 MHz | 1515 | - |
| 909 | demo-arvr | 45 °C → 1516 MHz | 633 MHz | 1515 | - |
| 910 | demo-navigation | 39 °C → 1516 MHz | 633 MHz | 1515 | - |
| 911 | demo-video | 40 °C → 1785 MHz | 633 MHz | 1515 | - |
| 914 | demo-videochat | 40 °C → 1785 MHz | 633 MHz | 1515 | - |
| 915 | demo-camera | 40 °C → 1401 MHz | 787 MHz | 1515 | - |
| 916 | demo-4k | 40 °C → 1286 MHz | 787 MHz | 1515 | - |
| 918 | demo-tgame | 45 °C → 1516 MHz | 633 MHz | 1515 | - |
| 919 | demo-mgame | 43 °C → 1516 MHz | 787 MHz | 1515 | - |
| 926 | demo-highfps | 40 °C → 1516 MHz | 480 MHz | 1515 | - |
| 950 | demo-per-normal | 45 °C → 1516 MHz | 633 MHz | 1515 | - |
| 957 | demo-per-class0 | 45 °C → 1516 MHz | 633 MHz | 1515 | - |
| 961 | demo-per-video | 45 °C → 1516 MHz | 633 MHz | 1515 | - |
| 1400 | demo-hp-normal | 40 °C → 1632 MHz | 480 MHz | 1515 | - |
| 1401 | demo-hp-mgame | 43 °C → 1401 MHz | 480 MHz | 1515 | - |

Every rule of every profile (sensor, device, trigger range, targets, polling) is in
[docs/SCONFIGS.md](docs/SCONFIGS.md), generated from the decrypted configs. Hysteresis (`clr`) and the
intermediate tiers stay in the config files.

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

- The rc copies mi_thermald's service block: same `charger` and `boot` triggers, `group system`, and
  `seclabel u:r:mi_thermald:s0`.
- That domain only works if the binary carries the entrypoint label `u:object_r:mi_thermald_exec:s0`.
  A `hal_thermal_default_exec` label with the same rc will not transition. The `hal_thermal_default` domain
  is also denied several sysfs nodes the daemon reads.
- Remove `mi_thermald`, `thermal-engine-v2` and their rc files, or two services will fight over the same nodes.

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
