//! Native Rust implementation of `android.hardware.thermal.IThermal/default`
//! directly over LLNDK `libbinder_ndk.so`.
//!
//! Wire-verified against `android.hardware.thermal-V2-ndk.so` (`version = 2`,
//! `hash = "2f49c78011338b42b43d5d0e250d9b520850cc1f"`) plus forward-compatible
//! transaction `12` (`forecastSkinTemperature`) for AIDL V3 framework clients
//! and `AIBinder_Class_setOnDump` for `dumpsys android.hardware.thermal.IThermal/default`.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::register_and_join_binder_service;

#[cfg(not(target_os = "android"))]
pub fn register_and_join_binder_service() -> Result<(), String> {
    Err("Binder service runtime requires Android target".to_string())
}
