use std::env::var_os;
use std::ffi::{OsStr, OsString};
use std::path::Path;

const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

pub(super) fn file_names(name: &Path) -> Vec<OsString> {
    let pathext = var_os("PATHEXT")
        .filter(|pathext| !pathext.is_empty())
        .unwrap_or_else(|| DEFAULT_PATHEXT.into());
    let pathext = pathext.to_string_lossy();
    let extensions: Vec<&str> =
        pathext.split(';').filter(|extension| extension.starts_with('.')).collect();
    let has_extension = name.extension().and_then(OsStr::to_str).is_some_and(|current| {
        extensions
            .iter()
            .any(|extension| extension.trim_start_matches('.').eq_ignore_ascii_case(current))
    });
    if has_extension {
        return vec![name.as_os_str().to_owned()];
    }
    extensions
        .iter()
        .map(|extension| {
            let mut file_name = name.as_os_str().to_owned();
            file_name.push(extension);
            file_name
        })
        .collect()
}

pub(super) fn is_executable(path: &Path) -> bool {
    path.is_file()
}
