use super::MachineId;

const PATHS: [&str; 3] =
    ["/etc/machine-id", "/sys/class/dmi/id/product_uuid", "/var/lib/dbus/machine-id"];

impl MachineId {
    pub(super) fn from_operating_system() -> Option<Self> {
        PATHS.iter().find_map(|path| {
            Self::from_first_line(&String::from_utf8_lossy(&gg_fs::read(path).ok()?))
        })
    }
}
