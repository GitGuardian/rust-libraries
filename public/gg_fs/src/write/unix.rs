use std::fs::{self, Metadata, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
use std::path::Path;

use super::OP;
use crate::error::{Context, Result};
use crate::file::File;
use crate::mode::Mode;

const FILE_BITS: u32 = 0o666;

/// Creates `path` exclusively for writing, never with a wider mode than the
/// final one.
pub(super) fn create_temp(path: &Path, mode: Mode) -> io::Result<fs::File> {
    let requested = mode.explicit_bits(FILE_BITS).unwrap_or(FILE_BITS);
    OpenOptions::new().write(true).create_new(true).mode(requested).open(path)
}

/// Gives `file` the owner and group of `original`. A process that may not set
/// them, or whose user namespace does not map them, leaves `file` as it is.
pub(super) fn keep_owner(file: &fs::File, original: &Metadata) -> io::Result<()> {
    let created = file.metadata()?;
    let owner = (original.uid(), original.gid());
    if (created.uid(), created.gid()) == owner {
        return Ok(());
    }
    fchown(file, Some(owner.0), Some(owner.1)).or_else(|err| match err.kind() {
        io::ErrorKind::PermissionDenied | io::ErrorKind::InvalidInput => Ok(()),
        _ => Err(err),
    })
}

/// Sets the permission bits that `mode` gives a new file, if it gives any.
pub(super) fn set_new_mode(file: &fs::File, mode: Mode) -> io::Result<()> {
    mode.explicit_bits(FILE_BITS)
        .map_or(Ok(()), |bits| file.set_permissions(Permissions::from_mode(bits)))
}

/// Sets the permission bits of `file` for [`Mode::Exact`] and
/// [`Mode::WorldReadable`].
pub(super) fn set_exact_mode(file: &fs::File, mode: Mode) -> io::Result<()> {
    match mode {
        Mode::Exact(_) | Mode::WorldReadable => set_new_mode(file, mode),
        Mode::Umask | Mode::HostUmask => Ok(()),
    }
}

/// Returns whether `metadata` has the mode that `mode` requires of an existing
/// file.
pub(super) fn has_mode(metadata: &Metadata, mode: Mode) -> bool {
    match mode {
        Mode::Exact(_) | Mode::WorldReadable => mode
            .explicit_bits(FILE_BITS)
            .is_some_and(|bits| metadata.mode() & 0o7777 == bits & 0o7777),
        Mode::Umask | Mode::HostUmask => true,
    }
}

/// Flushes `dir` to disk.
pub(super) fn sync_dir(dir: &Path) -> Result<()> {
    File::open(dir)?.sync_all().context(OP, dir)
}
