//! `thermal-sysfs`: kernel thermal zones, mi_thermald-style virtual/simulated sensors,
//! vote-arbitrated cooling devices (with SM8735 Dynamic TTJ) and kernel Netlink uevents.

pub mod devices;
pub mod netlink;
pub mod sensors;

pub use devices::{BoostMode, DeviceManager};
pub use netlink::{drain_thermal_uevent, open_thermal_uevent_netlink_fd};
pub use sensors::{read_int_file, SensorManager, SensorSample};
