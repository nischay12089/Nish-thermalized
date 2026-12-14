# Architecture

A Rust port of `android.hardware.thermal-service.qti` for ColorOS 17. It replaces the stock HAL, `mi_thermald` and `thermal-engine-v2` with one daemon that exposes the AIDL `IThermal` HAL and runs mi_thermald's scenario-driven control. Every threshold comes from the device's own `thermal-*.conf` files; none are hard-coded here, apart from the stock HAL's per-sensor severity table.

## Crates

| Crate | Role | mi_thermald source |
|---|---|---|
| `thermal-ffi` | libc / property / logging bindings | - |
| `thermal-types` | AIDL types, `SconfigId`, rule structs | - |
| `thermal-config` | AES-128-CBC config decode (`thermalopenssl.h`), region map, `[sconfig:file]` map, `thermald-devices.conf`, rule parser | `config.c` |
| `thermal-sysfs` | zones, virtual/simulated sensors, `DeviceManager` (vote arbitration, `cpu_limits`, hotplug, Dynamic TTJ), stock HAL severity tables | `sensors_core.c`, `devices.c` |
| `thermal-engine` | `algo_monitor`, `algo_ss`, `algo_sic`, `boost`, ColorOS scene mapping, epoll/timerfd loop | `algo_ss_v_monitor.c`, `algo_sic_chrono.c`, `algo_boost_report_ttj.c` |
| `thermal-aidl` | NDK binder `IThermal` service | stock QTI HAL |
| `bins/thermal-service` | entry point (`--self-test`, `--dump-status`) | `main.c` |

## Flow

1. Startup: decode configs, load the `thermal-global-mode` profile (it defines the sensors that stay registered), reset every device to its default.
2. `sconfig` (from the ColorOS scene or an external write to `thermal_message/sconfig`) selects a file through the map; fallbacks are the global-mode file, then `thermal-backup.conf`. Rules whose sensor or device is unknown are dropped, the old votes are cleared, and the new profile is evaluated at once with `ss` fast-forward.
3. Rules: `monitor` and `sic` use per-tier `trig`/`clr` hysteresis; `ss` is stateless on `trig`, gated by `cpu_nolimit_temp`, and steps CPU frequency levels one per tick.
4. `DeviceManager::vote` arbitrates per device (max for `select_higher`, otherwise min), clamps to an active boost target and writes only on change.
5. A virtual sensor's refresh period is a device (default 1000 ms) that `[MONITOR-SENSOR0]` rules vote on.
6. `thermal_message/boost` lifts devices for `time:` ms (3 s default); `dynamic_tj` reprograms the SM8735 `trip_point_2_temp` of the GPU/CPU zones.

## Not ported

IPA branches (no `ipa` zone on this board), DFS report tracking, `thermal-boost.conf` (not referenced by the map and not decodable with the standard key), PID/chrono (not part of mi_thermald's rule set).

## Build

```
cargo +stable-x86_64-pc-windows-gnu test --workspace
cargo build --release --target aarch64-linux-android -p thermal-service
```

The artifact is `thermal_service_qti` (rustc rejects dots in crate names); install it as `android.hardware.thermal-service.qti`. `THERMAL_CONFIG_DIR=<dir of decrypted confs>` enables the real-config conformance test.
