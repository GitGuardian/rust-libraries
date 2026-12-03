use std::ffi::CStr;

use super::Hostname;

pub(super) fn current() -> Option<Hostname> {
    let mut buffer = [0u8; 256];
    // SAFETY: The length passed is the length of the buffer.
    let status = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
    if status != 0 {
        return None;
    }
    let name = CStr::from_bytes_until_nul(&buffer).ok()?;
    Some(Hostname(name.to_string_lossy().into_owned()))
}
