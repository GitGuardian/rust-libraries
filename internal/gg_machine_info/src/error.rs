use std::io;
use std::path::PathBuf;

/// An error from [`MachineId::current`](crate::MachineId::current).
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MachineIdError {
    /// No home directory could be determined.
    #[error("no home directory could be determined")]
    NoHome,
    /// The `machine_id` file exists and cannot be read.
    #[error("{}: cannot read: {error}", path.display())]
    Read {
        /// The path that could not be read.
        path: PathBuf,
        error: io::Error,
    },
    /// The `machine_id` file cannot be written.
    #[error("{}: cannot write: {error}", path.display())]
    Write {
        /// The path that could not be written.
        path: PathBuf,
        error: io::Error,
    },
}

impl MachineIdError {
    pub(crate) fn read(error: gg_fs::Error) -> Self {
        Self::Read {
            path: error.path().to_path_buf(),
            error: io::Error::new(error.kind(), error.cause().to_string()),
        }
    }

    pub(crate) fn write(error: gg_fs::Error) -> Self {
        Self::Write {
            path: error.path().to_path_buf(),
            error: io::Error::new(error.kind(), error.cause().to_string()),
        }
    }
}
