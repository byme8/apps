pub mod capture;
pub mod devices;
pub mod policy;

pub use capture::{AudioSource, CaptureError, LevelCallback, Recording};
pub use devices::input_devices;
pub use policy::{DeviceEntry, DevicePolicy, NoInputReason};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InputDevice {
    pub id: String,
    pub name: String,
}
