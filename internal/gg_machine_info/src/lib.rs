#![doc = include_str!("../README.md")]

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
compile_error!("gg_machine_info supports linux, macos and windows only");

mod error;
mod hostname;
mod machine_id;
mod operating_system;
mod user;

pub use error::MachineIdError;
pub use hostname::Hostname;
pub use machine_id::MachineId;
pub use operating_system::OperatingSystem;
pub use user::User;
