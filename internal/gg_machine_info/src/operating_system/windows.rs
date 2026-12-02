use std::ptr;

use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows_sys::w;

use super::OperatingSystem;

const FIRST_WINDOWS_11_BUILD: u32 = 22000;

pub(super) fn current() -> OperatingSystem {
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        dwMajorVersion: 0,
        dwMinorVersion: 0,
        dwBuildNumber: 0,
        dwPlatformId: 0,
        szCSDVersion: [0; 128],
    };
    // SAFETY: `version` is valid for writes and records its own size.
    unsafe { RtlGetVersion(&mut version) };
    let build = version.dwBuildNumber;
    let mut name = [0u16; 256];
    let mut name_size = size_of_val(&name) as u32;
    // SAFETY: The key and value names are NUL-terminated, and `name_size` is
    // the size of the buffer in bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
            w!("ProductName"),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            name.as_mut_ptr().cast(),
            &mut name_size,
        )
    };
    let name = name
        .split(|unit| *unit == 0)
        .next()
        .filter(|name| status == 0 && !name.is_empty())
        .map(String::from_utf16_lossy)
        .map(|name| match name.strip_prefix("Windows 10") {
            Some(edition) if build >= FIRST_WINDOWS_11_BUILD => format!("Windows 11{edition}"),
            _ => name,
        });
    OperatingSystem {
        id: "windows".to_owned(),
        name,
        version: Some(format!("{}.{}.{build}", version.dwMajorVersion, version.dwMinorVersion)),
        build: Some(build.to_string()),
        codename: None,
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// GIVEN this machine
    /// WHEN the operating system is read
    /// THEN it has the version that `ver` prints and a Windows name
    #[test]
    fn operating_system_is_the_one_that_ver_prints() {
        let output = Command::new("cmd").args(["/C", "ver"]).output().unwrap();
        let expected = String::from_utf8(output.stdout).unwrap();

        let operating_system = current();

        assert_eq!(operating_system.id, "windows");
        assert!(expected.contains(operating_system.version.as_deref().unwrap()), "{expected}");
        assert!(operating_system.name.unwrap().starts_with("Windows"));
    }
}
