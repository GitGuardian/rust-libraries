use std::ffi::CStr;
use std::ptr;

use super::OperatingSystem;

pub(super) fn current() -> OperatingSystem {
    let version = sysctl(c"kern.osproductversion");
    let name = match &version {
        Some(version) => format!("macOS {version}"),
        None => "macOS".to_owned(),
    };
    OperatingSystem {
        id: "macos".to_owned(),
        name: Some(name),
        version,
        build: sysctl(c"kern.osversion"),
        codename: None,
    }
}

fn sysctl(name: &CStr) -> Option<String> {
    let mut buffer = [0u8; 64];
    let mut length = buffer.len();
    // SAFETY: `name` is NUL-terminated, and `length` is the length of the
    // buffer.
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &mut length,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return None;
    }
    let value = CStr::from_bytes_until_nul(&buffer).ok()?.to_str().ok()?;
    (!value.is_empty()).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    fn sw_vers(flag: &str) -> String {
        let output = Command::new("/usr/bin/sw_vers").arg(flag).output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// GIVEN this machine
    /// WHEN the operating system is read
    /// THEN it has the version and the build that `sw_vers` prints
    #[test]
    fn operating_system_is_the_one_that_sw_vers_prints() {
        let version = sw_vers("-productVersion");
        let expected = OperatingSystem {
            id: "macos".to_owned(),
            name: Some(format!("macOS {version}")),
            version: Some(version),
            build: Some(sw_vers("-buildVersion")),
            codename: None,
        };

        assert_eq!(current(), expected);
    }
}
