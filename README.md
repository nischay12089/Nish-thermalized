# Nish-thermalizer

Unified Rust rewrite of **`android.hardware.thermal-service.qti`** (`android.hardware.thermal.IThermal/default` AIDL V2/V3 HAL + full scenario-driven thermal control engine) engineered specifically for **POCO F7 (`onyx`, Snapdragon 8s Gen 4 / SM8735, SoC ID `655`)** running **ColorOS 17**.

- **Compiled Service Binary Name:** `android.hardware.thermal-service.qti` (`/vendor/bin/hw/android.hardware.thermal-service.qti`)
- **Architecture & Hardware Mapping:** See [ARCHITECTURE.md](ARCHITECTURE.md)

## Key Capabilities
- **Native AIDL `IThermal/default` Service (`libbinder_ndk.so`)**: Full V2 (`2f49c78011338b42b43d5d0e250d9b520850cc1f`) + V3 (`forecastSkinTemperature`) implementation with death-linked `IThermalChangedCallback` / `ICoolingDeviceChangedCallback` notifications and live `dumpsys` diagnostics.
- **ColorOS 17 <-> Xiaomi `sconfig` Bridge**: Automatically maps ColorOS High Performance (`high_performance_mode_on`), Balanced, and Low Power / Battery Saver (`low_power` / `super_powersave`) modes + `/proc/oplus_power/top_process` foreground scenes (Gaming, Genshin/StarRail, Camera, 4K, Video, Navigation, Phone, Fast Charging, Benchmark) to Xiaomi's factory-calibrated `/odm/etc/thermal-*.conf` profiles (decrypted in-memory via pure-Rust AES-128-CBC).
- **Complete Multi-Timer Algorithm Suite**:
  - `Virtual` & `Simulated` sensors (`VIRTUAL-SENSOR0` 7-zone weighted skin estimator with 3-sample history, `BAT_SOC`, `TEMP_AWARE`, ColorOS Horae `shell_*` sync)
  - Dynamic polling timer rescaling (`[MONITOR-SENSOR0]` adapting sensor timers `10s / 5s / 1s`)
  - `Monitor` (normal & `reverse` BCL hysteresis, multi-device `+` actions)
  - `SS` (Step-Wise discrete frequency table stepping + `cpu_nolimit_temp` gating)
  - `PID` (Proportional-Integral-Derivative closed-loop frequency controller)
  - `SIC` (Smart Incremental Charging 3-tap PID current controller driving `xm_power` `wired_chg_curr*` & `oplus_chg` `cool_down`)
  - `Chrono` (persistent `timerfd` multi-minute countdown rules surviving `sconfig` transitions)
  - `Boost` (`thermal_message/boost` + `thermalbreakboostconfig.xml` temperature-tiered launch/scroll `PerfBreak` with timeout timers)
  - `Dynamic TTJ` (SM8735 6 GPU + 9 CPU `trip_point_2_temp` junction target controller)

## Build
```powershell
# Host unit tests
cargo test --workspace

# Android AArch64 release binary (/vendor/bin/hw/android.hardware.thermal-service.qti)
cargo build --release --target aarch64-linux-android -p thermal-service
```
