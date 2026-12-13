# Architecture & Layout — `android.hardware.thermal-service.qti` for POCO F7 (`onyx`) on ColorOS 17

## 1. Problem Statement: Why Both Stock Daemons Misbehave on ColorOS 17 (`onyx`)

On POCO F7 (`onyx`, Snapdragon 8s Gen 4 / `SM8735` / `TUNA`, SoC ID `655`) running a ColorOS 17 (`CPH2793IN`) port:

1. **Why Stock Xiaomi `mi_thermald` Fails on ColorOS 17**:
   - Xiaomi's userspace daemon (`mi_thermald`) relies on HyperOS framework services (`Joyose` / `PowerKeeper`) writing scenario IDs (`sconfig`) to `/sys/class/thermal/thermal_message/sconfig`.
   - ColorOS 17 (`horae`, `osensemanager`, `oplus_perf_service`, `HighPerfTileService`) does **not** drive Xiaomi `sconfig` IDs for gaming, camera, video, navigation, High-Performance mode (`50`), or Low-Power / Battery Saver mode (`500`). As a result, `sconfig` stays stuck on stale values (e.g., `27` charge), clamping CPU7 to `1.67 GHz` (out of `3.20 GHz`) and GPU cooling state to `4` even at `35°C` idle.
   - Furthermore, Xiaomi's ODM India map (`thermal-map-india.conf`) maps `[27:thermal-in-charge.conf]`, while `/odm/etc/` only ships `thermal-charge.conf`, causing config-switch misses during charging.

2. **Why Stock OnePlus Nord 6 `oplus_thermal` (`android.hardware.thermal-service.qti` + `thermal-engine-v2`) Fails on POCO F7**:
   - Nord 6's `thermalConfig.cpp` expects thermal zone names `gpuss-0..7`, `nspss-0..3`, `pm8550b-ibat-lvl0`, and `skin-msm-therm` / `quiet-therm`.
   - POCO F7's `SM8735` kernel exposes `gpu-0..5`, `nsphvx-0..1` + `nsphmx-0..1`, `pm7550ba-ibat-lvl0..1`, and underscore thermistors (`quiet_therm`, `cpu_therm`, `pa_therm0..1`, `wifi_therm`, `charger_therm`, `batt_therm`, `display_therm`, `flash_therm`, `conn_therm`).
   - Running `android.hardware.thermal-service.qti`, `mi_thermald`, and `thermal-engine-v2` simultaneously causes 3-way sysfs voting conflicts and duplicate Binder registrations on `android.hardware.thermal.IThermal/default`.

---

## 2. Unified Rust Architecture (`android.hardware.thermal-service.qti`)

This project replaces the fragmented daemons with a single, modular Rust service compiled to `/vendor/bin/hw/android.hardware.thermal-service.qti` and built from 6 dedicated library crates:

```mermaid
flowchart TD
    subgraph ColorOS["ColorOS 17 Framework & Kernel State"]
        TS["system_server: ThermalManagerService"]
        HR["ColorOS Horae / OSense / PowerMonitor"]
        PM["ColorOS Power Modes: HighPerf / Balanced / LowPower"]
        FG["/proc/oplus_power/top_process & top-app cpuset"]
        SC["/sys/class/thermal/thermal_message/sconfig & boost & dynamic_tj"]
    end

    subgraph Service["/vendor/bin/hw/android.hardware.thermal-service.qti (Rust)"]
        AIDL["thermal-aidl: IThermal V2/V3 Binder NDK Service"]
        SCENE["thermal-engine: ColorOsSceneManager (Power Mode + Foreground -> sconfig)"]
        TIMERS["thermal-engine: timerfd + epoll Multi-Rate Scheduler & Dynamic Sensor Timers"]
        ALGOS["thermal-engine: Virtual | Monitor | SS | PID | SIC | Chrono | Boost | Dynamic TTJ"]
        CFG["thermal-config: AES-128 Decryptor + Xiaomi sconfig & QTI Config Parser"]
        SYSFS["thermal-sysfs: SM8735 Zone Reader, Vote Arbitrator & Netlink Trip Listener"]
    end

    subgraph Hardware["POCO F7 (onyx / SM8735 / SoC 655) Kernel Interfaces"]
        TZ["77x /sys/class/thermal/thermal_zone* + shell_front/frame/back"]
        CDEV["66x /sys/class/thermal/cooling_device* (cpufreq, cluster, pause, gpu, cdsp, fps, battery)"]
        CHG["/sys/class/xm_power/charger/charger_thermal/wired_chg_curr* + oplus_chg/battery/cool_down"]
        TM["/sys/class/thermal/thermal_message/* (cpu_limits, temp_state, modem, wifi, brightness)"]
    end

    TS <-->|"Binder AIDL IThermal/default"| AIDL
    HR <-->|"shell_* zones & IThermalChangedCallback"| AIDL
    PM --> SCENE
    FG --> SCENE
    SC <-->|"inotify"| SCENE
    SCENE -->|"Hot-reload active profile"| CFG
    CFG --> ALGOS
    TIMERS --> ALGOS
    ALGOS -->|"Multi-rule vote arbitration"| SYSFS
    SYSFS <--> TZ
    SYSFS --> CDEV
    SYSFS --> CHG
    SYSFS --> TM
    SYSFS -->|"Severity & cdev change events"| AIDL
```

---

## 3.Crate Layout (`Cargo.toml` Workspace)

| Crate | Type | Role |
| :--- | :--- | :--- |
| `crates/thermal-ffi` | `lib` | Low-level FFI bindings for Linux (`timerfd`, `epoll`, `inotify`, `AF_NETLINK`) and Android (`libbinder_ndk.so`, `liblog.so`, `libc.so` system properties) |
| `crates/thermal-types` | `lib` | AIDL `IThermal` V2/V3 types, POCO F7 (`SM8735`) sensor & threshold definitions, cooling descriptors, `PowerMode`, `SconfigScenario`, and rule AST |
| `crates/thermal-config` | `lib` | Native AES-128-CBC decryptor (`thermalopenssl.h` + white-box key support), `thermal-map*.conf` / `thermal-*.conf` / `thermald-devices.conf` / `thermalbreakboostconfig.xml` / `thermal-engine.conf` parsers, and built-in `onyx` fallback profiles |
| `crates/thermal-sysfs` | `lib` | `thermal_zone*` & `cooling_device*` discovery, `VIRTUAL-SENSOR0` 7-zone weighted estimator (`last_temp`, `lastx2_temp`, `lastx3_temp`), Horae shell-zone sync, multi-client vote arbitrator (`select_higher` max/min), SM8735 Dynamic TTJ writer, and Netlink uevent listener |
| `crates/thermal-engine` | `lib` | `timerfd` + `epoll` scheduler with dynamic sensor timer scaling (`[MONITOR-SENSOR0]`), `Monitor`, `SS` (Step-Wise), `PID`, `SIC` (Smart Incremental Charging), `Chrono` (persistent delayed timers), `Boost` (`PerfBreak`), `Dynamic TTJ`, and `ColorOsSceneManager` |
| `crates/thermal-aidl` | `lib` | `android.hardware.thermal.IThermal/default` NDK Binder service (V2 hash `2f49c78011338b42b43d5d0e250d9b520850cc1f` + V3 `forecastSkinTemperature`), death-linked callback dispatch, and `dumpsys` live telemetry |
| `bins/thermal-service` | `bin` | Entrypoint compiling to **`android.hardware.thermal-service.qti`** (plus `--self-test` & `--dump-status` CLI diagnostics) |

---

## 4. POCO F7 (`onyx`, SM8735, SoC ID `655`) Sensor & Threshold Mapping

| AIDL `TemperatureType` | Exposed HAL Label | Kernel Thermal Zone(s) / Formula | Hot Thresholds (`LIGHT`, `MOD`, `SEV`, `CRIT`, `EMERG`, `SHUT`) |
| :--- | :--- | :--- | :--- |
| `CPU (0)` | `CPU0`, `CPU1` | `cpu-0-0-0`, `cpu-0-1-0` (Silver `policy0`, max `2.016 GHz`) | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `CPU (0)` | `CPU2`, `CPU3`, `CPU4` | `cpu-1-0-0`, `cpu-1-1-0`, `cpu-1-2-0` (Gold `policy2`, max `3.014 GHz`) | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `CPU (0)` | `CPU5`, `CPU6` | `cpu-1-3-0`, `cpu-1-4-0` (Gold+ `policy5`, max `2.803 GHz`) | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `CPU (0)` | `CPU7` | `cpu-2-0-0` / max(`cpu-2-0-0..2`) (Prime `policy7`, max `3.206 GHz`) | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `GPU (1)` | `GPU0` .. `GPU5` | `gpu-0` .. `gpu-5` | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `NPU (9)` | `nsp0` .. `nsp3` | `nsphvx-0`, `nsphvx-1`, `nsphmx-0`, `nsphmx-1` | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `SKIN (3)` | `skin` & `VIRTUAL-SENSOR0` | `(242*battery + 424*pa_therm0 - 165*pa_therm1 + 715*quiet_therm - 228*charger_therm + 222*wifi_therm - 268*cpu_therm)/1000 + 1034` mC (fallback `quiet_therm`) | `[39°C, 42°C, 45°C, 48°C, 51°C, 90°C]` |
| `BATTERY (2)` | `battery`, `batt_therm` | `/sys/class/power_supply/battery/temp` (×100 mC) & `batt_therm` | `[—, —, 48°C, 55°C, 60°C, 80°C]` |
| `USB_PORT (4)` | `conn_therm`, `conn_therm2` | `conn_therm`, `conn_therm2` | `[—, —, 52°C, 58°C, 65°C, 90°C]` |
| `POWER_AMPLIFIER (5)` | `pa_therm0`, `pa_therm1` | `pa_therm0`, `pa_therm1` | `[—, —, 55°C, 62°C, 70°C, 95°C]` |
| `BCL_VOLTAGE (6)` | `vbat` | `vbat` (`mV -> V`, cold thresholds) | Cold: `[—, —, 3.2V, —, —, 3.0V]` |
| `BCL_CURRENT (7)` | `ibat` | `pm7550ba-ibat-lvl0` (`mA -> A`) | `[—, —, 9.0A, 10.0A, 11.0A, 11.5A]` |
| `BCL_PERCENTAGE (8)` | `socd` | `socd` (`%`) | `[—, —, 90%, 95%, 98%, 99%]` |
| `DISPLAY (11)` | `display_therm` | `display_therm` | `[—, —, 48°C, 52°C, 58°C, 85°C]` |
| `MODEM (12)` | `mdmss-0` .. `mdmss-3` | `mdmss-0` .. `mdmss-3` | `[—, —, 95°C, 102°C, 110°C, 125°C]` |
| `SOC (13)` | `aoss-0..3`, `cpuss-0..1`, `ddr-0`, `video` | Respective TSENS zones | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `WIFI (14)` | `wifi_therm` | `wifi_therm` | `[—, —, 50°C, 55°C, 62°C, 90°C]` |
| `CAMERA (15)` | `camera-0`, `camera-1` | `camera-0`, `camera-1` | `[—, —, 95°C, 105°C, 115°C, 125°C]` |
| `FLASHLIGHT (16)` | `flash_therm` | `flash_therm` | `[—, —, 60°C, 65°C, 75°C, 95°C]` |

---

## 5. ColorOS 17 Scenario & Power-Mode -> `sconfig` Mapping

`ColorOsSceneManager` continuously reconciles ColorOS power modes, `/proc/oplus_power/top_process`, charging/screen state, and explicit `/sys/class/thermal/thermal_message/sconfig` writes:

| ColorOS Context / Power Mode | Active `sconfig` | Loaded ODM Config (with automatic fallback) | Behavior |
| :--- | ---: | :--- | :--- |
| **Balanced (Default Desktop/Apps)** | `0` | `thermal-in-normal.conf` | Full `3.20 GHz` Prime headroom when cool; progressive `SS` + `SIC` + `Monitor` |
| **High Performance Mode** (`high_performance_mode_on=1`) | `50` | `thermal-in-per-normal.conf` | Elevated sustained clocks & relaxed early `SS` steps (`per-*` variants for video `61`, nav `60`) |
| **Low Power / Battery Saver** (`low_power=1` / `super_powersave=1`) | `500` | `thermal-in-hp-normal.conf` | Efficiency-capped clocks (`cpu7 <= 2.17 GHz`, `cpu2/5 <= 2.32 GHz`) & tighter thermal budget |
| **Heavy Gaming** (PUBG, BGMI, FreeFire, CODM, MLBB, Fortnite) | `19` / `501` | `thermal-in-mgame.conf` (`501` `hp-mgame` in Low Power) | Sustained gaming curve (`36°C..46°C` smooth 700 mC steps, GPU state `0..3`, tailored charging `SIC`) |
| **Genshin Impact / Honkai Star Rail** | `20` / `25` | `thermal-in-yuanshen.conf` / `thermal-in-xingtie.conf` | Dedicated Hoyoverse sustained frame-stability & charging curves |
| **Camera / 4K Recording** (`com.oplus.camera`) | `15` / `16` | `thermal-in-camera.conf` / `thermal-in-4k.conf` | Protects ISP/flash (`flash_therm`) & case comfort while preserving burst capture |
| **Video & Streaming** (YouTube, Netflix, Prime, Reels) | `11` / `61` | `thermal-in-video.conf` / `thermal-in-per-video.conf` | Optimized decode efficiency & cool skin target |
| **Navigation** (Google Maps, Waze) | `10` / `60` | `thermal-in-navigation.conf` / `thermal-in-per-navigation.conf` | Bright-screen + GPS + 5G sustained thermal budget |
| **Voice / Video Call** (Dialer, WhatsApp, Meet, Zoom) | `5` / `14` | `thermal-in-phone.conf` / `thermal-in-videochat.conf` | Strict earpiece/handheld comfort envelope |
| **Screen-Off / Fast Charging** (`usb_online=1, screen_state=0`) | `27` | `thermal-charge.conf` (auto-resolved from `thermal-in-charge.conf`) | Full `22A` (`15.6A` dual-pump) `SIC` closed-loop fast-charge thermal controller |
| **Benchmark / NoLimits** (`sconfig=6` or benchmark package) | `6` | `thermal-in-nolimits.conf` | Unlocks `51°C` skin ceiling + `Dynamic TTJ` (`105°C` GPU / `118°C` CPU) |
