use std::path::Path;
use std::time::Duration;
use std::{fmt, fs, io};

use gg_fs::locations::{Dir, Locations};
use gg_fs::{Cause, FileLock, Mode, ReadOptions, Trust, WriteOptions};
use uuid::Uuid;

use crate::MachineIdError;

#[cfg_attr(target_os = "linux", path = "machine_id/linux.rs")]
#[cfg_attr(target_os = "macos", path = "machine_id/macos.rs")]
#[cfg_attr(windows, path = "machine_id/windows.rs")]
mod imp;

const FILE_NAME: &str = "machine_id";
const LOCK_FILE_NAME: &str = "machine_id.lock";
const LOCK_TIMEOUT: Duration = Duration::from_secs(5);
const READ_CAP: u64 = 64 * 1024;
const RANDOM_ID_SUFFIX: u128 = 0x917_90a7_d1a0;
const RANDOM_ID_SUFFIX_BITS: u32 = 44;
const UNINITIALIZED: &str = "uninitialized";
const PLACEHOLDERS: [u128; 6] = [
    0,
    u128::MAX,
    0x0300_0200_0400_0500_0006_0007_0008_0009,
    0x0302_0100_0504_0706_0809_0a0b_0c0d_0e0f,
    0x1000_0000_0000_8000_0040_0000_0000_0000,
    0xfefe_fefe_fefe_fefe_fefe_fefe_fefe_fefe,
];

/// The identifier of a machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineId(String);

impl MachineId {
    /// Returns the identifier of this machine.
    ///
    /// # Errors
    ///
    /// This function will return an error if the operating system provides no
    /// identifier and `~/.ggshield/machine_id` cannot be read or created.
    pub fn current() -> Result<Self, MachineIdError> {
        if let Some(id) = Self::from_operating_system() {
            return Ok(id);
        }
        Self::from_file(&Locations::current())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the identifier stored in `~/.ggshield/machine_id`. A missing
    /// file is created with a random identifier.
    fn from_file(locations: &Locations) -> Result<Self, MachineIdError> {
        let home = locations.dir(Dir::Home).map_err(|_| MachineIdError::NoHome)?;
        let directory = home.join(".ggshield");
        let path = directory.join(FILE_NAME);
        if let Some(id) = Self::read(&path)? {
            return Ok(id);
        }
        let _lock = FileLock::lock(directory.join(LOCK_FILE_NAME), LOCK_TIMEOUT)
            .map_err(MachineIdError::write)?;
        if let Some(id) = Self::read(&path)? {
            return Ok(id);
        }
        let random = Uuid::new_v4().as_u128() >> RANDOM_ID_SUFFIX_BITS << RANDOM_ID_SUFFIX_BITS;
        let id = Self(Uuid::from_u128(random | RANDOM_ID_SUFFIX).to_string());
        if path.is_symlink() {
            fs::remove_file(&path)
                .map_err(|error| MachineIdError::Write { path: path.clone(), error })?;
        }
        let options =
            WriteOptions { mode: Mode::WorldReadable, durable: true, ..WriteOptions::default() };
        gg_fs::write_with(&path, format!("{id}\n"), &options).map_err(MachineIdError::write)?;
        Ok(id)
    }

    /// Returns the identifier stored in the file at `path`, or `None` if the
    /// file is missing, blank, not trusted or not a regular file.
    fn read(path: &Path) -> Result<Option<Self>, MachineIdError> {
        let options = ReadOptions { cap: READ_CAP, trust: Trust::RootOrHomeOwner };
        match gg_fs::read_to_string_with(path, &options) {
            Ok(contents) => Ok(Self::from_first_line(&contents)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) if matches!(error.cause(), Cause::Untrusted(_)) => Ok(None),
            Err(error) if matches!(error.cause(), Cause::NotRegularFile) => Ok(None),
            Err(error) => Err(MachineIdError::read(error)),
        }
    }

    /// Returns the first line of `contents` that is not blank, if any.
    fn from_first_line(contents: &str) -> Option<Self> {
        let line = contents.lines().map(str::trim).find(|line| !line.is_empty())?;
        Some(Self(line.to_owned()))
    }

    /// Returns whether the identifier is a value that many machines share.
    fn is_placeholder(&self) -> bool {
        self.0 == UNINITIALIZED
            || Uuid::parse_str(&self.0).is_ok_and(|uuid| PLACEHOLDERS.contains(&uuid.as_u128()))
    }
}

impl From<String> for MachineId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for MachineId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl fmt::Display for MachineId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gg_fs::temp::TempDir;
    use yare::parameterized;

    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    fn locations(home: &TempDir) -> Locations {
        Locations::from_env([("GG_USER_HOME_DIR", home.path().to_path_buf())])
    }

    fn file(home: &TempDir) -> PathBuf {
        home.path().join(".ggshield").join(FILE_NAME)
    }

    fn store(home: &TempDir, contents: &str) {
        let options = WriteOptions { mode: Mode::WorldReadable, ..WriteOptions::default() };
        gg_fs::create_dir_all(home.path().join(".ggshield")).unwrap();
        gg_fs::write_with(file(home), contents, &options).unwrap();
    }

    /// GIVEN the contents of an identifier file
    /// WHEN the identifier is read from them
    /// THEN it is the first line that is not blank, without surrounding spaces
    #[parameterized(
        single_line = { "abc\n", Some("abc") },
        surrounding_spaces = { "  abc \r\n", Some("abc") },
        blank_lines_first = { "\n \nabc\ndef\n", Some("abc") },
        empty = { "", None },
        blank = { " \n\n", None },
    )]
    fn identifier_is_the_first_line_that_is_not_blank(contents: &str, expected: Option<&str>) {
        assert_eq!(MachineId::from_first_line(contents), expected.map(MachineId::from));
    }

    /// GIVEN an identifier
    /// WHEN it is checked
    /// THEN only a value that many machines share is a placeholder
    #[parameterized(
        uninitialized = { "uninitialized", true },
        all_zero = { "00000000000000000000000000000000", true },
        all_zero_with_dashes = { "00000000-0000-0000-0000-000000000000", true },
        all_ones = { "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF", true },
        vendor_default = { "03000200-0400-0500-0006-000700080009", true },
        machine_id = { ID, false },
        uuid = { "4c4c4544-0044-4810-8057-b5c04f4a5331", false },
        other_text = { "laptop-7", false },
    )]
    fn placeholder_is_recognized(id: &str, expected: bool) {
        assert_eq!(MachineId::from(id).is_placeholder(), expected);
    }

    /// GIVEN a home directory without an identifier file
    /// WHEN the identifier is read from the file
    /// THEN the file is created with a random identifier that has the fixed
    /// suffix
    #[test]
    fn missing_file_is_created() {
        let home = TempDir::new("machine_id").unwrap();

        let id = MachineId::from_file(&locations(&home)).unwrap();

        assert!(Uuid::parse_str(id.as_str()).is_ok());
        assert!(id.as_str().ends_with("91790a7d1a0"));
        assert_eq!(fs::read_to_string(file(&home)).unwrap(), format!("{id}\n"));
    }

    /// GIVEN an identifier file
    /// WHEN the identifier is read from the file
    /// THEN it is the stored identifier
    #[test]
    fn stored_identifier_is_returned() {
        let home = TempDir::new("machine_id").unwrap();
        store(&home, &format!("{ID}\n"));

        let id = MachineId::from_file(&locations(&home)).unwrap();

        assert_eq!(id, MachineId::from(ID));
    }

    /// GIVEN a home directory without an identifier file
    /// WHEN the identifier is read from the file twice
    /// THEN both reads return the same identifier
    #[test]
    fn created_identifier_is_kept() {
        let home = TempDir::new("machine_id").unwrap();
        let locations = locations(&home);

        let first = MachineId::from_file(&locations).unwrap();
        let second = MachineId::from_file(&locations).unwrap();

        assert_eq!(first, second);
    }

    /// GIVEN a blank identifier file
    /// WHEN the identifier is read from the file
    /// THEN the file is replaced with a new identifier
    #[test]
    fn blank_file_is_replaced() {
        let home = TempDir::new("machine_id").unwrap();
        store(&home, " \n");

        let id = MachineId::from_file(&locations(&home)).unwrap();

        assert_eq!(fs::read_to_string(file(&home)).unwrap(), format!("{id}\n"));
    }

    /// GIVEN an identifier file that other users can write
    /// WHEN the identifier is read from the file
    /// THEN the file is replaced with a new identifier that only the owner
    /// can write
    #[cfg(unix)]
    #[test]
    fn file_writable_by_others_is_replaced() {
        use std::os::unix::fs::PermissionsExt;

        let home = TempDir::new("machine_id").unwrap();
        store(&home, &format!("{ID}\n"));
        fs::set_permissions(file(&home), fs::Permissions::from_mode(0o666)).unwrap();

        let id = MachineId::from_file(&locations(&home)).unwrap();

        assert_ne!(id, MachineId::from(ID));
        assert_eq!(fs::metadata(file(&home)).unwrap().permissions().mode() & 0o777, 0o644);
    }

    /// GIVEN a symbolic link in place of the identifier file
    /// WHEN the identifier is read from the file
    /// THEN the link is replaced with a file, and its target is unchanged
    #[cfg(unix)]
    #[test]
    fn symbolic_link_is_replaced() {
        let home = TempDir::new("machine_id").unwrap();
        let target = home.path().join("target");
        fs::write(&target, ID).unwrap();
        fs::create_dir(home.path().join(".ggshield")).unwrap();
        std::os::unix::fs::symlink(&target, file(&home)).unwrap();

        let id = MachineId::from_file(&locations(&home)).unwrap();

        assert_ne!(id, MachineId::from(ID));
        assert!(!file(&home).is_symlink());
        assert_eq!(fs::read_to_string(target).unwrap(), ID);
    }
}
