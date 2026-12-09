use std::env::{split_paths, var_os};
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf, absolute};

use crate::error::{Cause, Error, Result};

const OP: &str = "find";

#[cfg_attr(unix, path = "unix.rs")]
#[cfg_attr(windows, path = "windows.rs")]
mod imp;

/// Options for finding an executable with [`find_executable_with`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindOptions {
    /// The directories to search, in the format of `PATH`. Defaults to `None`,
    /// which searches the `PATH` of the process.
    pub path: Option<OsString>,
}

/// Returns the absolute path of the executable `name` in the `PATH` of the
/// process, as [`find_executable_with`] does with the default options.
///
/// # Errors
///
/// This function will return the errors of [`find_executable_with`].
pub fn find_executable(name: impl AsRef<OsStr>) -> Result<PathBuf> {
    find_executable_with(name, &FindOptions::default())
}

/// Returns the absolute path of the first executable file named `name` in the
/// directories of `options.path`.
///
/// Empty entries are skipped, so the current directory is searched only when
/// an entry names it. On Windows, a `name` without an extension of `PATHEXT`
/// is tried with each of them, and the path returned spells the extension as
/// `PATHEXT` does. A `name` with one of them is searched as it is.
///
/// # Errors
///
/// This function will return [`Cause::InvalidPath`] if `name` is not a file
/// name, and an error of kind [`io::ErrorKind::NotFound`] if no directory holds
/// the executable.
pub fn find_executable_with(name: impl AsRef<OsStr>, options: &FindOptions) -> Result<PathBuf> {
    let name = Path::new(name.as_ref());
    if name.file_name() != Some(name.as_os_str()) {
        return Err(Error::new(OP, name, Cause::InvalidPath("not a file name")));
    }
    let path = options.path.clone().or_else(|| var_os("PATH")).unwrap_or_default();
    let file_names = imp::file_names(name);
    split_paths(&path)
        .filter(|directory| !directory.as_os_str().is_empty())
        .filter_map(|directory| absolute(directory).ok())
        .flat_map(|directory| file_names.iter().map(move |file_name| directory.join(file_name)))
        .find(|candidate| imp::is_executable(candidate))
        .ok_or_else(|| Error::with_kind(OP, name, io::ErrorKind::NotFound, "not found in PATH"))
}
