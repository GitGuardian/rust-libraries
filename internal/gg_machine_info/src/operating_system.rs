#[cfg_attr(target_os = "linux", path = "operating_system/linux.rs")]
#[cfg_attr(target_os = "macos", path = "operating_system/macos.rs")]
#[cfg_attr(windows, path = "operating_system/windows.rs")]
mod imp;

/// The operating system of a machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatingSystem {
    /// The identifier of the system: the distribution id on Linux, `macos` or
    /// `windows`.
    pub id: String,
    /// The display name of the system.
    pub name: Option<String>,
    /// The version number.
    pub version: Option<String>,
    /// The build number, on macOS and Windows.
    pub build: Option<String>,
    /// The code name of the release, on Linux.
    pub codename: Option<String>,
}

impl OperatingSystem {
    /// Returns the operating system of this machine.
    pub fn current() -> Self {
        imp::current()
    }
}
