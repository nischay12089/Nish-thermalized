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
