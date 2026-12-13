//! Kernel thermal Uevent Netlink (`NETLINK_KOBJECT_UEVENT`) socket opener & parser.
//!
//! Integrates directly with `epoll` in `thermal-engine` so hardware trip-point
//! crossings wake the HAL immediately without busy polling.

#[cfg(any(target_os = "android", target_os = "linux"))]
pub fn open_thermal_uevent_netlink_fd() -> Option<i32> {
    use std::ffi::c_void;
    use std::mem::size_of;
    use thermal_ffi::linux::{
        bind, getpid, sockaddr_nl, socket, AF_NETLINK, NETLINK_KOBJECT_UEVENT, SOCK_CLOEXEC,
        SOCK_DGRAM, SOCK_NONBLOCK,
    };

    unsafe {
        let fd = socket(
            AF_NETLINK,
            SOCK_DGRAM | SOCK_NONBLOCK | SOCK_CLOEXEC,
            NETLINK_KOBJECT_UEVENT,
        );
        if fd < 0 {
            return None;
        }
        let addr = sockaddr_nl {
            nl_family: AF_NETLINK as u16,
            nl_pad: 0,
            nl_pid: getpid() as u32,
            nl_groups: 1, // UDEV_MONITOR_KERNEL multicast group
        };
        if bind(
            fd,
            &addr as *const sockaddr_nl as *const c_void,
            size_of::<sockaddr_nl>() as u32,
        ) < 0
        {
            thermal_ffi::linux::close(fd);
            return None;
        }
        Some(fd)
    }
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
pub fn open_thermal_uevent_netlink_fd() -> Option<i32> {
    None
}

/// Drains pending netlink uevent packets from `fd` and returns `true` if any
/// `SUBSYSTEM=thermal` or `SUBSYSTEM=power_supply` event arrived.
#[cfg(any(target_os = "android", target_os = "linux"))]
pub fn drain_thermal_uevent(fd: i32) -> bool {
    use std::ffi::c_void;
    use thermal_ffi::linux::recv;

    let mut buf = [0u8; 4096];
    let mut relevant = false;
    loop {
        let n = unsafe { recv(fd, buf.as_mut_ptr() as *mut c_void, buf.len(), 0) };
        if n <= 0 {
            break;
        }
        let pkt = &buf[..n as usize];
        let text = String::from_utf8_lossy(pkt);
        if text.contains("SUBSYSTEM=thermal")
            || text.contains("THERMAL_ZONE")
            || text.contains("SUBSYSTEM=power_supply")
        {
            relevant = true;
        }
    }
    relevant
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
pub fn drain_thermal_uevent(_fd: i32) -> bool {
    false
}
