//! Native Rust implementation of `android.hardware.thermal.IThermal/default`
//! directly over LLNDK `libbinder_ndk.so`.
//!
//! Wire-verified against `android.hardware.thermal-V2-ndk.so` (`version = 2`,
//! `hash = "2f49c78011338b42b43d5d0e250d9b520850cc1f"`) plus forward-compatible
//! transaction `12` (`forecastSkinTemperature`) for AIDL V3 framework clients
//! and `AIBinder_Class_setOnDump` for `dumpsys android.hardware.thermal.IThermal/default`.

use std::ffi::{c_char, c_int, c_void};
use std::sync::{Arc, Mutex, OnceLock};

use thermal_engine::{EngineCore, HalEventCallback, ThermalEngineRuntime};
use thermal_ffi::*;
use thermal_types::{
    CoolingDevice, CoolingType, Temperature, TemperatureThreshold, TemperatureType,
};

pub const ITHERMAL_DESCRIPTOR: &[u8] = b"android.hardware.thermal.IThermal\0";
pub const ITHERMAL_SERVICE_INSTANCE: &[u8] = b"android.hardware.thermal.IThermal/default\0";
pub const ITHERMAL_CB_DESCRIPTOR: &[u8] = b"android.hardware.thermal.IThermalChangedCallback\0";
pub const ICOOLING_CB_DESCRIPTOR: &[u8] =
    b"android.hardware.thermal.ICoolingDeviceChangedCallback\0";

pub const ITHERMAL_V2_VERSION: i32 = 2;
pub const ITHERMAL_V2_HASH: &str = "2f49c78011338b42b43d5d0e250d9b520850cc1f";

/* Transaction codes verified from BpThermal in android.hardware.thermal-V2-ndk.so */
const TX_GET_COOLING_DEVICES: transaction_code_t = FIRST_CALL_TRANSACTION + 0; // 1
const TX_GET_COOLING_DEVICES_WITH_TYPE: transaction_code_t = FIRST_CALL_TRANSACTION + 1; // 2
const TX_GET_TEMPERATURES: transaction_code_t = FIRST_CALL_TRANSACTION + 2; // 3
const TX_GET_TEMPERATURES_WITH_TYPE: transaction_code_t = FIRST_CALL_TRANSACTION + 3; // 4
const TX_GET_TEMPERATURE_THRESHOLDS: transaction_code_t = FIRST_CALL_TRANSACTION + 4; // 5
const TX_GET_TEMPERATURE_THRESHOLDS_WITH_TYPE: transaction_code_t = FIRST_CALL_TRANSACTION + 5; // 6
const TX_REGISTER_THERMAL_CHANGED_CB: transaction_code_t = FIRST_CALL_TRANSACTION + 6; // 7
const TX_REGISTER_THERMAL_CHANGED_CB_WITH_TYPE: transaction_code_t = FIRST_CALL_TRANSACTION + 7; // 8
const TX_UNREGISTER_THERMAL_CHANGED_CB: transaction_code_t = FIRST_CALL_TRANSACTION + 8; // 9
const TX_REGISTER_COOLING_CHANGED_CB_WITH_TYPE: transaction_code_t = FIRST_CALL_TRANSACTION + 9; // 10
const TX_UNREGISTER_COOLING_CHANGED_CB: transaction_code_t = FIRST_CALL_TRANSACTION + 10; // 11
const TX_FORECAST_SKIN_TEMPERATURE: transaction_code_t = FIRST_CALL_TRANSACTION + 11; // 12 (V3 compat)

struct ThermalCbEntry {
    binder_addr: usize,
    filter: Option<TemperatureType>,
}

struct CoolingCbEntry {
    binder_addr: usize,
    filter: CoolingType,
}

pub struct ThermalHalContext {
    pub core: Arc<Mutex<EngineCore>>,
    thermal_cbs: Mutex<Vec<ThermalCbEntry>>,
    cooling_cbs: Mutex<Vec<CoolingCbEntry>>,
}

#[cfg(target_os = "android")]
impl Drop for ThermalHalContext {
    fn drop(&mut self) {
        if let Ok(mut cbs) = self.thermal_cbs.lock() {
            for e in cbs.drain(..) {
                unsafe { AIBinder_decStrong(e.binder_addr as *mut AIBinder) };
            }
        }
        if let Ok(mut cbs) = self.cooling_cbs.lock() {
            for e in cbs.drain(..) {
                unsafe { AIBinder_decStrong(e.binder_addr as *mut AIBinder) };
            }
        }
    }
}

static GLOBAL_HAL_CTX: OnceLock<Arc<ThermalHalContext>> = OnceLock::new();

#[cfg(target_os = "android")]
mod android_impl {
    use super::*;

    static THERMAL_CB_CLASS: OnceLock<usize> = OnceLock::new();
    static COOLING_CB_CLASS: OnceLock<usize> = OnceLock::new();

    unsafe extern "C" fn noop_on_create(args: *mut c_void) -> *mut c_void {
        args
    }
    unsafe extern "C" fn noop_on_destroy(_user_data: *mut c_void) {}
    unsafe extern "C" fn noop_on_transact(
        _binder: *mut AIBinder,
        _code: transaction_code_t,
        _in_p: *const AParcel,
        _out_p: *mut AParcel,
    ) -> binder_status_t {
        STATUS_UNKNOWN_TRANSACTION
    }

    fn get_thermal_cb_class() -> *const AIBinder_Class {
        let addr = *THERMAL_CB_CLASS.get_or_init(|| unsafe {
            AIBinder_Class_define(
                ITHERMAL_CB_DESCRIPTOR.as_ptr() as *const c_char,
                noop_on_create,
                noop_on_destroy,
                noop_on_transact,
            ) as usize
        });
        addr as *const AIBinder_Class
    }

    fn get_cooling_cb_class() -> *const AIBinder_Class {
        let addr = *COOLING_CB_CLASS.get_or_init(|| unsafe {
            AIBinder_Class_define(
                ICOOLING_CB_DESCRIPTOR.as_ptr() as *const c_char,
                noop_on_create,
                noop_on_destroy,
                noop_on_transact,
            ) as usize
        });
        addr as *const AIBinder_Class
    }

    unsafe fn write_ok_header(out: *mut AParcel) -> binder_status_t {
        let st = AStatus_newOk();
        let rc = AParcel_writeStatusHeader(out, st);
        AStatus_delete(st);
        rc
    }

    unsafe fn write_illegal_arg_header(out: *mut AParcel) -> binder_status_t {
        let st = AStatus_fromExceptionCode(EX_ILLEGAL_ARGUMENT);
        let rc = AParcel_writeStatusHeader(out, st);
        AStatus_delete(st);
        rc
    }

    /// Exact match to `Temperature::writeToParcel(AParcel*)` (`0x17df0`).
    unsafe fn write_temperature_parcelable(
        parcel: *mut AParcel,
        t: &Temperature,
    ) -> binder_status_t {
        let pos0 = AParcel_getDataPosition(parcel);
        let mut rc = AParcel_writeInt32(parcel, 0);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt32(parcel, t.temp_type as i32);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeString(
            parcel,
            t.name.as_ptr() as *const c_char,
            t.name.len() as i32,
        );
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeFloat(parcel, t.value);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt32(parcel, t.throttling_status as i32);
        if rc != STATUS_OK {
            return rc;
        }
        let pos1 = AParcel_getDataPosition(parcel);
        AParcel_setDataPosition(parcel, pos0);
        AParcel_writeInt32(parcel, pos1 - pos0);
        AParcel_setDataPosition(parcel, pos1);
        STATUS_OK
    }

    /// Exact match to `TemperatureThreshold::writeToParcel(AParcel*)` (`0x18254`).
    unsafe fn write_threshold_parcelable(
        parcel: *mut AParcel,
        th: &TemperatureThreshold,
    ) -> binder_status_t {
        let pos0 = AParcel_getDataPosition(parcel);
        let mut rc = AParcel_writeInt32(parcel, 0);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt32(parcel, th.temp_type as i32);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeString(
            parcel,
            th.name.as_ptr() as *const c_char,
            th.name.len() as i32,
        );
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeFloatArray(
            parcel,
            th.hot_throttling_thresholds.as_ptr(),
            th.hot_throttling_thresholds.len() as i32,
        );
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeFloatArray(
            parcel,
            th.cold_throttling_thresholds.as_ptr(),
            th.cold_throttling_thresholds.len() as i32,
        );
        if rc != STATUS_OK {
            return rc;
        }
        let pos1 = AParcel_getDataPosition(parcel);
        AParcel_setDataPosition(parcel, pos0);
        AParcel_writeInt32(parcel, pos1 - pos0);
        AParcel_setDataPosition(parcel, pos1);
        STATUS_OK
    }

    /// Exact match to `CoolingDevice::writeToParcel(AParcel*)` (`0xc27c`).
    unsafe fn write_cooling_parcelable(
        parcel: *mut AParcel,
        cd: &CoolingDevice,
    ) -> binder_status_t {
        let pos0 = AParcel_getDataPosition(parcel);
        let mut rc = AParcel_writeInt32(parcel, 0);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt32(parcel, cd.cooling_type as i32);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeString(
            parcel,
            cd.name.as_ptr() as *const c_char,
            cd.name.len() as i32,
        );
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt64(parcel, cd.value);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt64(parcel, cd.power_limit_mw);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt64(parcel, cd.power_mw);
        if rc != STATUS_OK {
            return rc;
        }
        rc = AParcel_writeInt64(parcel, cd.time_window_ms);
        if rc != STATUS_OK {
            return rc;
        }
        let pos1 = AParcel_getDataPosition(parcel);
        AParcel_setDataPosition(parcel, pos0);
        AParcel_writeInt32(parcel, pos1 - pos0);
        AParcel_setDataPosition(parcel, pos1);
        STATUS_OK
    }

    unsafe extern "C" fn write_temp_elem(
        parcel: *mut AParcel,
        arr: *const c_void,
        idx: usize,
    ) -> binder_status_t {
        let slice = &*(arr as *const Vec<Temperature>);
        // Java `createTypedArray` reads a non-null flag before each element (NDK `AParcel_writeParcelable`).
        let rc = AParcel_writeInt32(parcel, 1);
        if rc != STATUS_OK {
            return rc;
        }
        write_temperature_parcelable(parcel, &slice[idx])
    }

    unsafe extern "C" fn write_thresh_elem(
        parcel: *mut AParcel,
        arr: *const c_void,
        idx: usize,
    ) -> binder_status_t {
        let slice = &*(arr as *const Vec<TemperatureThreshold>);
        // Java `createTypedArray` reads a non-null flag before each element (NDK `AParcel_writeParcelable`).
        let rc = AParcel_writeInt32(parcel, 1);
        if rc != STATUS_OK {
            return rc;
        }
        write_threshold_parcelable(parcel, &slice[idx])
    }

    unsafe extern "C" fn write_cooling_elem(
        parcel: *mut AParcel,
        arr: *const c_void,
        idx: usize,
    ) -> binder_status_t {
        let slice = &*(arr as *const Vec<CoolingDevice>);
        // Java `createTypedArray` reads a non-null flag before each element (NDK `AParcel_writeParcelable`).
        let rc = AParcel_writeInt32(parcel, 1);
        if rc != STATUS_OK {
            return rc;
        }
        write_cooling_parcelable(parcel, &slice[idx])
    }

    unsafe extern "C" fn ithermal_on_dump(
        _binder: *mut AIBinder,
        fd: c_int,
        _args: *const *const c_char,
        _num_args: u32,
    ) -> binder_status_t {
        let Some(ctx) = GLOBAL_HAL_CTX.get() else {
            return STATUS_OK;
        };
        let mut text = match ctx.core.lock() {
            Ok(mut c) => c.format_diagnostic_dump(),
            Err(_) => "Mutex poisoned\n".to_string(),
        };
        let t_cb_cnt = ctx.thermal_cbs.lock().map(|v| v.len()).unwrap_or(0);
        let c_cb_cnt = ctx.cooling_cbs.lock().map(|v| v.len()).unwrap_or(0);
        text.push_str(&format!(
            "Registered Callbacks: thermal={} cooling={}\n",
            t_cb_cnt, c_cb_cnt
        ));
        let _ = thermal_ffi::linux::write(fd, text.as_ptr() as *const c_void, text.len());
        STATUS_OK
    }

    unsafe extern "C" fn ithermal_on_transact(
        _binder: *mut AIBinder,
        code: transaction_code_t,
        in_parcel: *const AParcel,
        out_parcel: *mut AParcel,
    ) -> binder_status_t {
        let Some(ctx) = GLOBAL_HAL_CTX.get() else {
            return STATUS_NO_INIT;
        };

        match code {
            TX_GET_COOLING_DEVICES => {
                let cdevs = match ctx.core.lock() {
                    Ok(mut c) => c.query_cooling_devices(None),
                    Err(_) => Vec::new(),
                };
                write_ok_header(out_parcel);
                AParcel_writeParcelableArray(
                    out_parcel,
                    &cdevs as *const Vec<CoolingDevice> as *const c_void,
                    cdevs.len() as i32,
                    write_cooling_elem,
                )
            }
            TX_GET_COOLING_DEVICES_WITH_TYPE => {
                let mut raw_type: i32 = 0;
                let rc = AParcel_readInt32(in_parcel, &mut raw_type);
                if rc != STATUS_OK {
                    return rc;
                }
                let cdevs = match CoolingType::from_i32(raw_type) {
                    Some(ct) => ctx
                        .core
                        .lock()
                        .map(|mut c| c.query_cooling_devices(Some(ct)))
                        .unwrap_or_default(),
                    None => Vec::new(),
                };
                write_ok_header(out_parcel);
                AParcel_writeParcelableArray(
                    out_parcel,
                    &cdevs as *const Vec<CoolingDevice> as *const c_void,
                    cdevs.len() as i32,
                    write_cooling_elem,
                )
            }
            TX_GET_TEMPERATURES => {
                let temps = ctx
                    .core
                    .lock()
                    .map(|mut c| c.query_temperatures(None))
                    .unwrap_or_default();
                write_ok_header(out_parcel);
                AParcel_writeParcelableArray(
                    out_parcel,
                    &temps as *const Vec<Temperature> as *const c_void,
                    temps.len() as i32,
                    write_temp_elem,
                )
            }
            TX_GET_TEMPERATURES_WITH_TYPE => {
                let mut raw_type: i32 = 0;
                let rc = AParcel_readInt32(in_parcel, &mut raw_type);
                if rc != STATUS_OK {
                    return rc;
                }
                let tt = TemperatureType::from_i32(raw_type);
                let temps = ctx
                    .core
                    .lock()
                    .map(|mut c| c.query_temperatures(Some(tt)))
                    .unwrap_or_default();
                write_ok_header(out_parcel);
                AParcel_writeParcelableArray(
                    out_parcel,
                    &temps as *const Vec<Temperature> as *const c_void,
                    temps.len() as i32,
                    write_temp_elem,
                )
            }
            TX_GET_TEMPERATURE_THRESHOLDS => {
                let th = ctx
                    .core
                    .lock()
                    .map(|c| c.query_thresholds(None))
                    .unwrap_or_default();
                write_ok_header(out_parcel);
                AParcel_writeParcelableArray(
                    out_parcel,
                    &th as *const Vec<TemperatureThreshold> as *const c_void,
                    th.len() as i32,
                    write_thresh_elem,
                )
            }
            TX_GET_TEMPERATURE_THRESHOLDS_WITH_TYPE => {
                let mut raw_type: i32 = 0;
                let rc = AParcel_readInt32(in_parcel, &mut raw_type);
                if rc != STATUS_OK {
                    return rc;
                }
                let tt = TemperatureType::from_i32(raw_type);
                let th = ctx
                    .core
                    .lock()
                    .map(|c| c.query_thresholds(Some(tt)))
                    .unwrap_or_default();
                write_ok_header(out_parcel);
                AParcel_writeParcelableArray(
                    out_parcel,
                    &th as *const Vec<TemperatureThreshold> as *const c_void,
                    th.len() as i32,
                    write_thresh_elem,
                )
            }
            TX_REGISTER_THERMAL_CHANGED_CB => {
                let mut cb: *mut AIBinder = std::ptr::null_mut();
                let rc = AParcel_readStrongBinder(in_parcel, &mut cb);
                if rc != STATUS_OK {
                    return rc;
                }
                if cb.is_null() {
                    return write_illegal_arg_header(out_parcel);
                }
                if !AIBinder_associateClass(cb, get_thermal_cb_class()) {
                    AIBinder_decStrong(cb);
                    return write_illegal_arg_header(out_parcel);
                }
                let mut list = ctx.thermal_cbs.lock().unwrap();
                if list.iter().any(|e| e.binder_addr == cb as usize) {
                    AIBinder_decStrong(cb);
                    return write_illegal_arg_header(out_parcel);
                }
                list.push(ThermalCbEntry {
                    binder_addr: cb as usize,
                    filter: None,
                });
                write_ok_header(out_parcel)
            }
            TX_REGISTER_THERMAL_CHANGED_CB_WITH_TYPE => {
                let mut cb: *mut AIBinder = std::ptr::null_mut();
                let rc = AParcel_readStrongBinder(in_parcel, &mut cb);
                if rc != STATUS_OK {
                    return rc;
                }
                let mut raw_type: i32 = 0;
                let rc2 = AParcel_readInt32(in_parcel, &mut raw_type);
                if rc2 != STATUS_OK {
                    if !cb.is_null() {
                        AIBinder_decStrong(cb);
                    }
                    return rc2;
                }
                let tt = TemperatureType::from_i32(raw_type);
                if cb.is_null()
                    || matches!(tt, TemperatureType::BclVoltage | TemperatureType::BclCurrent)
                {
                    if !cb.is_null() {
                        AIBinder_decStrong(cb);
                    }
                    return write_illegal_arg_header(out_parcel);
                }
                if !AIBinder_associateClass(cb, get_thermal_cb_class()) {
                    AIBinder_decStrong(cb);
                    return write_illegal_arg_header(out_parcel);
                }
                let mut list = ctx.thermal_cbs.lock().unwrap();
                if list.iter().any(|e| e.binder_addr == cb as usize) {
                    AIBinder_decStrong(cb);
                    return write_illegal_arg_header(out_parcel);
                }
                list.push(ThermalCbEntry {
                    binder_addr: cb as usize,
                    filter: Some(tt),
                });
                write_ok_header(out_parcel)
            }
            TX_UNREGISTER_THERMAL_CHANGED_CB => {
                let mut cb: *mut AIBinder = std::ptr::null_mut();
                let rc = AParcel_readStrongBinder(in_parcel, &mut cb);
                if rc != STATUS_OK {
                    return rc;
                }
                if cb.is_null() {
                    return write_illegal_arg_header(out_parcel);
                }
                let target_addr = cb as usize;
                AIBinder_decStrong(cb); // drop temporary read ref
                let mut list = ctx.thermal_cbs.lock().unwrap();
                if let Some(pos) = list.iter().position(|e| e.binder_addr == target_addr) {
                    let removed = list.remove(pos);
                    AIBinder_decStrong(removed.binder_addr as *mut AIBinder);
                    write_ok_header(out_parcel)
                } else {
                    write_illegal_arg_header(out_parcel)
                }
            }
            TX_REGISTER_COOLING_CHANGED_CB_WITH_TYPE => {
                let mut cb: *mut AIBinder = std::ptr::null_mut();
                let rc = AParcel_readStrongBinder(in_parcel, &mut cb);
                if rc != STATUS_OK {
                    return rc;
                }
                let mut raw_type: i32 = 0;
                let rc2 = AParcel_readInt32(in_parcel, &mut raw_type);
                if rc2 != STATUS_OK {
                    if !cb.is_null() {
                        AIBinder_decStrong(cb);
                    }
                    return rc2;
                }
                let Some(ct) = CoolingType::from_i32(raw_type) else {
                    if !cb.is_null() {
                        AIBinder_decStrong(cb);
                    }
                    return write_illegal_arg_header(out_parcel);
                };
                if cb.is_null() || !AIBinder_associateClass(cb, get_cooling_cb_class()) {
                    if !cb.is_null() {
                        AIBinder_decStrong(cb);
                    }
                    return write_illegal_arg_header(out_parcel);
                }
                let mut list = ctx.cooling_cbs.lock().unwrap();
                if list.iter().any(|e| e.binder_addr == cb as usize) {
                    AIBinder_decStrong(cb);
                    return write_illegal_arg_header(out_parcel);
                }
                list.push(CoolingCbEntry {
                    binder_addr: cb as usize,
                    filter: ct,
                });
                write_ok_header(out_parcel)
            }
            TX_UNREGISTER_COOLING_CHANGED_CB => {
                let mut cb: *mut AIBinder = std::ptr::null_mut();
                let rc = AParcel_readStrongBinder(in_parcel, &mut cb);
                if rc != STATUS_OK {
                    return rc;
                }
                if cb.is_null() {
                    return write_illegal_arg_header(out_parcel);
                }
                let target_addr = cb as usize;
                AIBinder_decStrong(cb);
                let mut list = ctx.cooling_cbs.lock().unwrap();
                if let Some(pos) = list.iter().position(|e| e.binder_addr == target_addr) {
                    let removed = list.remove(pos);
                    AIBinder_decStrong(removed.binder_addr as *mut AIBinder);
                    write_ok_header(out_parcel)
                } else {
                    write_illegal_arg_header(out_parcel)
                }
            }
            TX_FORECAST_SKIN_TEMPERATURE => {
                let mut secs: i32 = 10;
                let rc = AParcel_readInt32(in_parcel, &mut secs);
                if rc != STATUS_OK {
                    return rc;
                }
                let forecast = ctx
                    .core
                    .lock()
                    .map(|mut c| c.forecast_skin(secs))
                    .unwrap_or(35.0);
                write_ok_header(out_parcel);
                AParcel_writeFloat(out_parcel, forecast)
            }
            TRANSACTION_GET_INTERFACE_VERSION => {
                write_ok_header(out_parcel);
                AParcel_writeInt32(out_parcel, ITHERMAL_V2_VERSION)
            }
            TRANSACTION_GET_INTERFACE_HASH => {
                write_ok_header(out_parcel);
                AParcel_writeString(
                    out_parcel,
                    ITHERMAL_V2_HASH.as_ptr() as *const c_char,
                    ITHERMAL_V2_HASH.len() as i32,
                )
            }
            _ => STATUS_UNKNOWN_TRANSACTION,
        }
    }

    pub fn notify_callbacks(
        ctx: &ThermalHalContext,
        changed_temps: &[Temperature],
        changed_cdevs: &[CoolingDevice],
    ) {
        if !changed_temps.is_empty() {
            if let Ok(mut list) = ctx.thermal_cbs.lock() {
                list.retain(|entry| unsafe {
                    let binder = entry.binder_addr as *mut AIBinder;
                    if !AIBinder_isAlive(binder) {
                        AIBinder_decStrong(binder);
                        return false;
                    }
                    for t in changed_temps {
                        if entry.filter.map_or(true, |f| f == t.temp_type) {
                            let mut in_p: *mut AParcel = std::ptr::null_mut();
                            if AIBinder_prepareTransaction(binder, &mut in_p) == STATUS_OK
                                && !in_p.is_null()
                            {
                                AParcel_writeInt32(in_p, 1);
                                write_temperature_parcelable(in_p, t);
                                let mut out_p: *mut AParcel = std::ptr::null_mut();
                                let rc = AIBinder_transact(
                                    binder,
                                    FIRST_CALL_TRANSACTION,
                                    &mut in_p,
                                    &mut out_p,
                                    FLAG_ONEWAY_NDK,
                                );
                                if !out_p.is_null() {
                                    AParcel_delete(out_p);
                                }
                                if rc == STATUS_DEAD_OBJECT {
                                    AIBinder_decStrong(binder);
                                    return false;
                                }
                            }
                        }
                    }
                    true
                });
            }
        }

        if !changed_cdevs.is_empty() {
            if let Ok(mut list) = ctx.cooling_cbs.lock() {
                list.retain(|entry| unsafe {
                    let binder = entry.binder_addr as *mut AIBinder;
                    if !AIBinder_isAlive(binder) {
                        AIBinder_decStrong(binder);
                        return false;
                    }
                    for cd in changed_cdevs {
                        if entry.filter == cd.cooling_type {
                            let mut in_p: *mut AParcel = std::ptr::null_mut();
                            if AIBinder_prepareTransaction(binder, &mut in_p) == STATUS_OK
                                && !in_p.is_null()
                            {
                                AParcel_writeInt32(in_p, 1);
                                write_cooling_parcelable(in_p, cd);
                                let mut out_p: *mut AParcel = std::ptr::null_mut();
                                let rc = AIBinder_transact(
                                    binder,
                                    FIRST_CALL_TRANSACTION,
                                    &mut in_p,
                                    &mut out_p,
                                    FLAG_ONEWAY_NDK,
                                );
                                if !out_p.is_null() {
                                    AParcel_delete(out_p);
                                }
                                if rc == STATUS_DEAD_OBJECT {
                                    AIBinder_decStrong(binder);
                                    return false;
                                }
                            }
                        }
                    }
                    true
                });
            }
        }
    }

    pub fn register_and_join_binder_service() -> Result<(), String> {
        // Initialize callback proxies before spawning runtime
        let _ = get_thermal_cb_class();
        let _ = get_cooling_cb_class();

        let cb: HalEventCallback = Box::new(|temps, cdevs| {
            if let Some(ctx) = GLOBAL_HAL_CTX.get() {
                notify_callbacks(ctx, temps, cdevs);
            }
        });

        let runtime = ThermalEngineRuntime::start(Some(cb));
        let ctx = Arc::new(ThermalHalContext {
            core: Arc::clone(&runtime.core),
            thermal_cbs: Mutex::new(Vec::new()),
            cooling_cbs: Mutex::new(Vec::new()),
        });
        let _ = GLOBAL_HAL_CTX.set(ctx);

        unsafe {
            ABinderProcess_setThreadPoolMaxThreadCount(2);
            ABinderProcess_startThreadPool();

            let clazz = AIBinder_Class_define(
                ITHERMAL_DESCRIPTOR.as_ptr() as *const c_char,
                noop_on_create,
                noop_on_destroy,
                ithermal_on_transact,
            );
            if clazz.is_null() {
                return Err("AIBinder_Class_define(IThermal) returned null".to_string());
            }
            AIBinder_Class_setOnDump(clazz, ithermal_on_dump);

            let binder = AIBinder_new(clazz, std::ptr::null_mut());
            if binder.is_null() {
                return Err("AIBinder_new(IThermal) returned null".to_string());
            }

            let status = AServiceManager_addService(
                binder,
                ITHERMAL_SERVICE_INSTANCE.as_ptr() as *const c_char,
            );
            AIBinder_decStrong(binder);

            if status != STATUS_OK {
                return Err(format!(
                    "AServiceManager_addService(IThermal/default) failed with status={status}"
                ));
            }

            tlog_info!(
                "Registered android.hardware.thermal.IThermal/default (AIDL V2 hash={})",
                ITHERMAL_V2_HASH
            );
            ABinderProcess_joinThreadPool();
        }
        runtime.shutdown();
        Ok(())
    }
}

#[cfg(target_os = "android")]
pub use android_impl::register_and_join_binder_service;

#[cfg(not(target_os = "android"))]
pub fn register_and_join_binder_service() -> Result<(), String> {
    let _ = (
        TX_GET_COOLING_DEVICES,
        TX_GET_COOLING_DEVICES_WITH_TYPE,
        TX_GET_TEMPERATURES,
        TX_GET_TEMPERATURES_WITH_TYPE,
        TX_GET_TEMPERATURE_THRESHOLDS,
        TX_GET_TEMPERATURE_THRESHOLDS_WITH_TYPE,
        TX_REGISTER_THERMAL_CHANGED_CB,
        TX_REGISTER_THERMAL_CHANGED_CB_WITH_TYPE,
        TX_UNREGISTER_THERMAL_CHANGED_CB,
        TX_REGISTER_COOLING_CHANGED_CB_WITH_TYPE,
        TX_UNREGISTER_COOLING_CHANGED_CB,
        TX_FORECAST_SKIN_TEMPERATURE,
        &GLOBAL_HAL_CTX,
        ThermalCbEntry {
            binder_addr: 0,
            filter: None,
        },
        CoolingCbEntry {
            binder_addr: 0,
            filter: CoolingType::Cpu,
        },
    );
    Err("Binder service runtime requires Android target".to_string())
}
