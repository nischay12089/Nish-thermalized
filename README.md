# Nish-thermalized

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Language: Rust](https://img.shields.io/badge/Language-Rust-orange.svg)
![Platform: Android](https://img.shields.io/badge/Platform-Android-green.svg)

A thermal HAL and thermal engine for Android, written in Rust. One daemon provides the AIDL `IThermal`
service and runs the device's scenario-based thermal profiles, replacing three separate vendor programs.

| Replaces | Role |
|---|---|
| `android.hardware.thermal-service.qti` | AIDL thermal HAL |
| `mi_thermald` | Scenario-based throttling and charge-current control |
| `thermal-engine-v2` | Userspace thermal engine |

## Features

- **Thermal HAL**: temperatures, thresholds, cooling devices and change callbacks for the Android framework.
- **Scenario profiles**: selects a thermal profile from the foreground app, power mode, charger and screen state.
- **CPU and GPU control**: applies per-cluster frequency limits in gradual steps, based on skin temperature.
- **Charging control**: regulates charge current by temperature, with optional speed and charge-level limits.
- **Idle mode**: reduces polling and pauses unused cores while the screen is off.
- **Device-driven**: reads thresholds and sensor definitions from the thermal configuration on the device.
- **App integration**: works with [NishTools](https://github.com/nischay12089/NishTool-Manager) for
  profiles, per-app scenes and charging options.

## Compatibility

Developed and tested on the POCO F7 (Snapdragon 8s Gen 4, SM8735) running ColorOS 17. Other devices need
their own configuration files and SELinux rules, and may need code changes.

## Building

Requirements:

- Rust with the `aarch64-linux-android` target
- Android NDK

```sh
rustup target add aarch64-linux-android
export ANDROID_NDK_CLANG=<ndk>/toolchains/llvm/prebuilt/<host>/bin/aarch64-linux-android35-clang
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$ANDROID_NDK_CLANG
cargo build --release --target aarch64-linux-android -p thermal-service
```

The binary is written to `target/aarch64-linux-android/release/thermal_service_qti`.

Run the tests on the host:

```sh
cargo test --workspace
```

## Installation

> **Warning**
> This replaces a core system service. A wrong SELinux label or policy rule can stop the device from booting.
> Back up the vendor partition first, and read the
> [installation details](docs/REFERENCE.md#installation-details) before you start.

1. Install the files:

   | File | Destination |
   |---|---|
   | `thermal_service_qti` | `/vendor/bin/hw/android.hardware.thermal-service.qti` |
   | `deploy/android.hardware.thermal-service.qti.rc` | `/vendor/etc/init/` |
   | `deploy/scene.json` (optional) | `/vendor/etc/scene.json` |

2. Label the binary `u:object_r:mi_thermald_exec:s0`.
3. Append `deploy/thermal_clients_sepolicy.cil` to `/vendor/etc/selinux/vendor_sepolicy.cil`.
4. Remove `mi_thermald`, `thermal-engine-v2` and their init scripts.
5. Reboot, then check the service:

   ```sh
   adb shell dumpsys android.hardware.thermal.IThermal/default
   ```

## Configuration

`scene.json` maps apps to thermal profiles. Changes are picked up without a restart, and a built-in copy is
used if the file is missing or invalid. See the
[format reference](docs/REFERENCE.md#scenejson-foreground-app---sconfig).

## Project structure

| Path | Contents |
|---|---|
| `bins/thermal-service` | Daemon entry point |
| `crates/thermal-aidl` | AIDL `IThermal` service |
| `crates/thermal-engine` | Thermal algorithms, scenarios and event loop |
| `crates/thermal-config` | Configuration loading and parsing |
| `crates/thermal-sysfs` | Sensors and cooling devices |
| `crates/thermal-types` | Shared types |
| `crates/thermal-ffi` | Native bindings |
| `deploy` | Init script, SELinux rules and default configuration |

## Documentation

- [Architecture](ARCHITECTURE.md)
- [Reference](docs/REFERENCE.md): behaviour, sensors, profiles and installation details
- [Thermal profiles](docs/SCONFIGS.md)
- [ColorOS mapping](docs/COLOROS_MAPPING.md)
- [Kernel nodes](docs/KERNEL_NODES.md)

## Disclaimer

This software controls thermal protection and charging. Use it at your own risk; the author is not
responsible for damage to your device. The project is not affiliated with Google, OPPO, Qualcomm or Xiaomi.

## License

Released under the [MIT License](LICENSE).

`deploy/targetresourceconfigs.xml` is a modified vendor file. It remains the property of Qualcomm Technologies,
Inc. and is not covered by the MIT License.
