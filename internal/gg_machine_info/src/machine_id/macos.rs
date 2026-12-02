use std::ffi::c_char;

use core_foundation::base::{CFAllocatorRef, CFType, CFTypeRef, TCFType, kCFAllocatorDefault};
use core_foundation::dictionary::CFMutableDictionaryRef;
use core_foundation::string::{CFString, CFStringRef};

use super::MachineId;

const MAIN_PORT_DEFAULT: u32 = 0;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingService(main_port: u32, matching: CFMutableDictionaryRef) -> u32;
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: CFStringRef,
        allocator: CFAllocatorRef,
        options: u32,
    ) -> CFTypeRef;
    fn IOObjectRelease(object: u32) -> i32;
}

impl MachineId {
    pub(super) fn from_operating_system() -> Option<Self> {
        let key = CFString::from_static_string("IOPlatformUUID");
        // SAFETY: The name is NUL-terminated. `IOServiceGetMatchingService`
        // accepts a null dictionary and releases the one it is given.
        let service = unsafe {
            let matching = IOServiceMatching(c"IOPlatformExpertDevice".as_ptr());
            IOServiceGetMatchingService(MAIN_PORT_DEFAULT, matching)
        };
        if service == 0 {
            return None;
        }
        // SAFETY: `service` is a live registry entry, which is released once,
        // and `key` is a live string.
        let property = unsafe {
            let property = IORegistryEntryCreateCFProperty(
                service,
                key.as_concrete_TypeRef(),
                kCFAllocatorDefault,
                0,
            );
            IOObjectRelease(service);
            property
        };
        if property.is_null() {
            return None;
        }
        // SAFETY: `property` is not null and this function owns it.
        let property = unsafe { CFType::wrap_under_create_rule(property) };
        Self::from_first_line(&property.downcast_into::<CFString>()?.to_string())
            .filter(|id| !id.is_placeholder())
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// GIVEN this machine
    /// WHEN the identifier is read from the operating system
    /// THEN it is the `IOPlatformUUID` that `ioreg` prints
    #[test]
    fn identifier_is_the_platform_uuid() {
        let output = Command::new("/usr/sbin/ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .unwrap();
        let output = String::from_utf8(output.stdout).unwrap();
        let line = output.lines().find(|line| line.contains("IOPlatformUUID")).unwrap();
        let uuid = line.rsplit('"').nth(1).unwrap();

        assert_eq!(MachineId::from_operating_system(), Some(MachineId::from(uuid)));
    }
}
