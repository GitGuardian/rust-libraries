use std::ffi::OsString;
use std::path::Path;

use crate::sys;

pub(super) fn file_names(name: &Path) -> Vec<OsString> {
    vec![name.as_os_str().to_owned()]
}

pub(super) fn is_executable(path: &Path) -> bool {
    path.is_file()
        && sys::c_path(path)
            .is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::X_OK) } == 0)
}
