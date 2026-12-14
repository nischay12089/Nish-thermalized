# Nish-thermalizer

Rust `android.hardware.thermal-service.qti` for ColorOS 17: AIDL `IThermal` plus mi_thermald's scenario-driven thermal control. See [ARCHITECTURE.md](ARCHITECTURE.md).

`thermal_service_qti --self-test` prints sensors, cooling devices and the active profile once, then restores device defaults.
