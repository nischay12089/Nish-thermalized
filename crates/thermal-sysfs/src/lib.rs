//! `thermal-sysfs`: Hardware abstraction over POCO F7 (`onyx`, SM8735) kernel
//! thermal zones, virtual/simulated sensors, multi-rule vote-arbitrated cooling
//! devices, dual Xiaomi/ColorOS fast-charging nodes, SM8735 Dynamic TTJ trips,
//! and kernel Netlink uevents.

pub mod cooling;
pub mod netlink;
pub mod sensors;

pub use cooling::CoolingManager;
pub use netlink::{drain_thermal_uevent, open_thermal_uevent_netlink_fd};
pub use sensors::{read_int_file, SensorManager, SensorSample};
