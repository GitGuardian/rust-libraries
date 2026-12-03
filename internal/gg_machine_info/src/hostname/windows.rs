use windows_sys::Win32::System::SystemInformation::{
    ComputerNamePhysicalDnsHostname, GetComputerNameExW,
};

use super::Hostname;

pub(super) fn current() -> Option<Hostname> {
    let mut buffer = [0u16; 256];
    let mut length = 256;
    // SAFETY: `length` is the length of the buffer.
    let found = unsafe {
        GetComputerNameExW(ComputerNamePhysicalDnsHostname, buffer.as_mut_ptr(), &mut length)
    };
    if found == 0 {
        return None;
    }
    let name = buffer.get(..usize::try_from(length).ok()?)?;
    Some(Hostname(String::from_utf16_lossy(name)))
}
