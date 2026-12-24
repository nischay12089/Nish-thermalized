//! Low-level FFI bindings for Android LLNDK (`libbinder_ndk.so`, `liblog.so`,
//! Bionic `libc.so` system properties) and Linux kernel interfaces (`timerfd`,
//! `epoll`, `inotify`, `AF_NETLINK`).
//!
//! Compiles cleanly on both `aarch64-linux-android` (real FFI) and host targets
//! (`x86_64-pc-windows-msvc` / Linux) so workspace unit tests run natively.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::{c_char, c_int, c_void};

pub type binder_status_t = i32;
pub type binder_exception_t = i32;
pub type transaction_code_t = u32;
pub type binder_flags_t = u32;

pub const STATUS_OK: binder_status_t = 0;
pub const STATUS_NO_INIT: binder_status_t = -19;
pub const STATUS_DEAD_OBJECT: binder_status_t = -32;
pub const STATUS_UNKNOWN_TRANSACTION: binder_status_t = -74;

pub const EX_ILLEGAL_ARGUMENT: binder_exception_t = -3;

/// `FLAG_ONEWAY | FLAG_PRIVATE_LOCAL` used by NDK-generated `Bp*` proxies.
pub const FLAG_ONEWAY_NDK: binder_flags_t = 0x1000_0001;

pub const FIRST_CALL_TRANSACTION: transaction_code_t = 0x0000_0001;
pub const INTERFACE_TRANSACTION: transaction_code_t = 0x5f4e_5446; // "_NTF"
pub const DUMP_TRANSACTION: transaction_code_t = 0x5f44_4d50; // "_DMP"
pub const TRANSACTION_GET_INTERFACE_VERSION: transaction_code_t = 0x00ff_ffff;
pub const TRANSACTION_GET_INTERFACE_HASH: transaction_code_t = 0x00ff_fffe;

#[repr(C)]
pub struct AIBinder {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AIBinder_Class {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AParcel {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AStatus {
    _private: [u8; 0],
}

pub type AIBinder_Class_onCreate = unsafe extern "C" fn(args: *mut c_void) -> *mut c_void;
pub type AIBinder_Class_onDestroy = unsafe extern "C" fn(userData: *mut c_void);
pub type AIBinder_Class_onTransact = unsafe extern "C" fn(
    binder: *mut AIBinder,
    code: transaction_code_t,
    in_parcel: *const AParcel,
    out_parcel: *mut AParcel,
) -> binder_status_t;

pub type AIBinder_onDump = unsafe extern "C" fn(
    binder: *mut AIBinder,
    fd: c_int,
    args: *const *const c_char,
    num_args: u32,
) -> binder_status_t;

pub type AParcel_writeParcelableElement =
    unsafe extern "C" fn(parcel: *mut AParcel, array_data: *const c_void, index: usize) -> binder_status_t;

/* Android log priorities */
pub const ANDROID_LOG_INFO: c_int = 4;
pub const ANDROID_LOG_WARN: c_int = 5;
pub const ANDROID_LOG_ERROR: c_int = 6;

#[cfg(target_os = "android")]
extern "C" {
    /* Binder Process & ServiceManager */
    pub fn ABinderProcess_setThreadPoolMaxThreadCount(numThreads: u32) -> bool;
    pub fn ABinderProcess_startThreadPool();
    pub fn ABinderProcess_joinThreadPool();
    pub fn AServiceManager_addService(
        binder: *mut AIBinder,
        instance: *const c_char,
    ) -> binder_status_t;

    /* AIBinder & Class */
    pub fn AIBinder_Class_define(
        interfaceDescriptor: *const c_char,
        onCreate: AIBinder_Class_onCreate,
        onDestroy: AIBinder_Class_onDestroy,
        onTransact: AIBinder_Class_onTransact,
    ) -> *mut AIBinder_Class;
    pub fn AIBinder_Class_setOnDump(clazz: *mut AIBinder_Class, onDump: AIBinder_onDump);
    pub fn AIBinder_new(clazz: *const AIBinder_Class, args: *mut c_void) -> *mut AIBinder;
    pub fn AIBinder_isAlive(binder: *const AIBinder) -> bool;
    pub fn AIBinder_decStrong(binder: *mut AIBinder);
    pub fn AIBinder_associateClass(
        binder: *mut AIBinder,
        clazz: *const AIBinder_Class,
    ) -> bool;
    pub fn AIBinder_prepareTransaction(
        binder: *mut AIBinder,
        in_parcel: *mut *mut AParcel,
    ) -> binder_status_t;
    pub fn AIBinder_transact(
        binder: *mut AIBinder,
        code: transaction_code_t,
        in_parcel: *mut *mut AParcel,
        out_parcel: *mut *mut AParcel,
        flags: binder_flags_t,
    ) -> binder_status_t;

    /* AParcel */
    pub fn AParcel_delete(parcel: *mut AParcel);
    pub fn AParcel_setDataPosition(parcel: *const AParcel, position: i32) -> binder_status_t;
    pub fn AParcel_getDataPosition(parcel: *const AParcel) -> i32;
    pub fn AParcel_readStrongBinder(
        parcel: *const AParcel,
        binder: *mut *mut AIBinder,
    ) -> binder_status_t;
    pub fn AParcel_writeStatusHeader(
        parcel: *mut AParcel,
        status: *const AStatus,
    ) -> binder_status_t;
    pub fn AParcel_writeString(
        parcel: *mut AParcel,
        string: *const c_char,
        length: i32,
    ) -> binder_status_t;
    pub fn AParcel_writeParcelableArray(
        parcel: *mut AParcel,
        arrayData: *const c_void,
        length: i32,
        elementWriter: AParcel_writeParcelableElement,
    ) -> binder_status_t;
    pub fn AParcel_writeInt32(parcel: *mut AParcel, value: i32) -> binder_status_t;
    pub fn AParcel_writeInt64(parcel: *mut AParcel, value: i64) -> binder_status_t;
    pub fn AParcel_writeFloat(parcel: *mut AParcel, value: f32) -> binder_status_t;
    pub fn AParcel_readInt32(parcel: *const AParcel, value: *mut i32) -> binder_status_t;
    pub fn AParcel_writeFloatArray(
        parcel: *mut AParcel,
        arrayData: *const f32,
        length: i32,
    ) -> binder_status_t;

    /* AStatus */
    pub fn AStatus_newOk() -> *mut AStatus;
    pub fn AStatus_fromExceptionCode(exception: binder_exception_t) -> *mut AStatus;
    pub fn AStatus_delete(status: *mut AStatus);

    /* Android Log & System Properties */
    pub fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    pub fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
}

/* Linux kernel syscalls (timerfd, epoll, inotify, netlink, write) on Android/Linux */
#[cfg(any(target_os = "android", target_os = "linux"))]
pub mod linux {
    use std::ffi::{c_char, c_int, c_uint, c_void};

    pub const CLOCK_MONOTONIC: c_int = 1;
    pub const CLOCK_BOOTTIME: c_int = 7;
    pub const TFD_NONBLOCK: c_int = 0o4000;
    pub const TFD_CLOEXEC: c_int = 0o2000000;

    pub const EPOLL_CLOEXEC: c_int = 0o2000000;
    pub const EPOLL_CTL_ADD: c_int = 1;
    pub const EPOLLIN: u32 = 0x001;

    pub const IN_NONBLOCK: c_int = 0o4000;
    pub const IN_CLOEXEC: c_int = 0o2000000;
    pub const IN_MODIFY: u32 = 0x0000_0002;
    pub const IN_CLOSE_WRITE: u32 = 0x0000_0008;
    pub const IN_MOVED_TO: u32 = 0x0000_0080;
    pub const IN_IGNORED: u32 = 0x0000_8000;

    pub const AF_NETLINK: c_int = 16;
    pub const SOCK_DGRAM: c_int = 2;
    pub const SOCK_CLOEXEC: c_int = 0o2000000;
    pub const SOCK_NONBLOCK: c_int = 0o4000;
    pub const NETLINK_KOBJECT_UEVENT: c_int = 15;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct timespec {
        pub tv_sec: i64,
        pub tv_nsec: i64,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct itimerspec {
        pub it_interval: timespec,
        pub it_value: timespec,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub union epoll_data_t {
        pub ptr: *mut c_void,
        pub fd: c_int,
        pub u32_: u32,
        pub u64_: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct epoll_event {
        pub events: u32,
        pub data: epoll_data_t,
    }

    #[repr(C)]
    pub struct inotify_event {
        pub wd: c_int,
        pub mask: u32,
        pub cookie: u32,
        pub len: u32,
    }

    #[repr(C)]
    pub struct sockaddr_nl {
        pub nl_family: u16,
        pub nl_pad: u16,
        pub nl_pid: u32,
        pub nl_groups: u32,
    }

    extern "C" {
        pub fn timerfd_create(clockid: c_int, flags: c_int) -> c_int;
        pub fn timerfd_settime(
            fd: c_int,
            flags: c_int,
            new_value: *const itimerspec,
            old_value: *mut itimerspec,
        ) -> c_int;
        pub fn epoll_create1(flags: c_int) -> c_int;
        pub fn epoll_ctl(
            epfd: c_int,
            op: c_int,
            fd: c_int,
            event: *mut epoll_event,
        ) -> c_int;
        pub fn epoll_wait(
            epfd: c_int,
            events: *mut epoll_event,
            maxevents: c_int,
            timeout: c_int,
        ) -> c_int;
        pub fn inotify_init1(flags: c_int) -> c_int;
        pub fn inotify_add_watch(fd: c_int, pathname: *const c_char, mask: u32) -> c_int;
        pub fn socket(domain: c_int, ty: c_int, protocol: c_int) -> c_int;
        pub fn bind(sockfd: c_int, addr: *const c_void, addrlen: c_uint) -> c_int;
        pub fn recv(sockfd: c_int, buf: *mut c_void, len: usize, flags: c_int) -> isize;
        pub fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
        pub fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
        pub fn close(fd: c_int) -> c_int;
        pub fn getpid() -> c_int;
        pub fn clock_gettime(clockid: c_int, tp: *mut timespec) -> c_int;
    }
}

/// Cross-platform structured logger writing to Android `logcat` (`thermal_hal`)
/// on Android and stderr on host test targets.
pub fn log_msg(prio: c_int, msg: &str) {
    #[cfg(target_os = "android")]
    {
        use std::ffi::CString;
        const TAG: &[u8] = b"thermal_hal\0";
        if let Ok(c_msg) = CString::new(msg) {
            unsafe {
                __android_log_write(prio, TAG.as_ptr() as *const c_char, c_msg.as_ptr());
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let lvl = match prio {
            ANDROID_LOG_ERROR => "ERROR",
            ANDROID_LOG_WARN => "WARN",
            ANDROID_LOG_INFO => "INFO",
            _ => "DEBUG",
        };
        eprintln!("[thermal_hal/{lvl}] {msg}");
    }
}

/// Milliseconds since boot including suspend (`CLOCK_BOOTTIME`); `Instant` stops while the phone sleeps.
pub fn boottime_ms() -> u64 {
    #[cfg(any(target_os = "android", target_os = "linux"))]
    {
        let mut ts = linux::timespec::default();
        // SAFETY: `ts` is a valid timespec and CLOCK_BOOTTIME exists on every Linux since 2.6.39.
        unsafe { linux::clock_gettime(linux::CLOCK_BOOTTIME, &mut ts) };
        ts.tv_sec as u64 * 1000 + ts.tv_nsec as u64 / 1_000_000
    }
    #[cfg(not(any(target_os = "android", target_os = "linux")))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
    }
}

/// Reads an Android system property (`__system_property_get`), returning `None`
/// if empty or when running on a non-Android host.
pub fn get_system_property(name: &str) -> Option<String> {
    #[cfg(target_os = "android")]
    {
        use std::ffi::{CStr, CString};
        let c_name = CString::new(name).ok()?;
        let mut buf = [0u8; 96];
        let len = unsafe {
            __system_property_get(c_name.as_ptr(), buf.as_mut_ptr() as *mut c_char)
        };
        if len <= 0 {
            return None;
        }
        let s = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char) }
            .to_string_lossy()
            .trim()
            .to_string();
        if s.is_empty() { None } else { Some(s) }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = name;
        None
    }
}

#[macro_export]
macro_rules! tlog_info {
    ($($arg:tt)*) => {
        $crate::log_msg($crate::ANDROID_LOG_INFO, &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! tlog_warn {
    ($($arg:tt)*) => {
        $crate::log_msg($crate::ANDROID_LOG_WARN, &format!($($arg)*))
    };
}

#[macro_export]
macro_rules! tlog_err {
    ($($arg:tt)*) => {
        $crate::log_msg($crate::ANDROID_LOG_ERROR, &format!($($arg)*))
    };
}
