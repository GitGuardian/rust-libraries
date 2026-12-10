use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;
use std::{fmt, fs};

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

use gg_fs::locations::{Dir, Locations};
use gg_fs::{FileLock, Mode, ReadOptions, ResultExt, Trust, WriteOptions};
use uuid::Uuid;

use crate::User;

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

static CURRENT: OnceLock<MachineId> = OnceLock::new();

/// The identifier of a machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineId(String);

impl MachineId {
    /// Returns the identifier of this machine, computed once per process. If
    /// the operating system provides none, it is the identifier stored in
    /// `~/.ggshield/machine_id`, or a new one that is stored there if possible.
    pub fn current() -> Self {
        CURRENT
            .get_or_init(|| {
                Self::from_operating_system()
                    .unwrap_or_else(|| Self::from_file(&Locations::current(), User::current().uid))
            })
            .clone()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the identifier stored in `~/.ggshield/machine_id`, or a new one.
    /// The new one replaces the file, unless a user other than `effective_uid`
    /// owns it or the file cannot be written.
    fn from_file(locations: &Locations, effective_uid: Option<u32>) -> Self {
        let random = Uuid::new_v4().as_u128() >> RANDOM_ID_SUFFIX_BITS << RANDOM_ID_SUFFIX_BITS;
        let minted = Self(Uuid::from_u128(random | RANDOM_ID_SUFFIX).to_string());
        let Ok(home) = locations.dir(Dir::Home) else {
            return minted;
        };
        let directory = home.join(".ggshield");
        let path = directory.join(FILE_NAME);
        if let Some(id) = Self::read(&path) {
            return id;
        }
        let Some(_lock) = FileLock::lock(directory.join(LOCK_FILE_NAME), LOCK_TIMEOUT).ok_or_log()
        else {
            return minted;
        };
        if let Some(id) = Self::read(&path) {
            return id;
        }
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            #[cfg(unix)]
            let owner = Some(metadata.uid());
            #[cfg(windows)]
            let owner = None;
            if owner != effective_uid {
                return minted;
            }
            if !metadata.is_file() && fs::remove_file(&path).is_err() {
                return minted;
            }
        }
        let options =
            WriteOptions { mode: Mode::WorldReadable, durable: true, ..WriteOptions::default() };
        gg_fs::write_with(&path, format!("{minted}\n"), &options).ok_or_log();
        minted
    }

    /// Returns the identifier stored in the file at `path`, or `None` if the
    /// file cannot be read, is not trusted or holds only blank lines.
    fn read(path: &Path) -> Option<Self> {
        let options =
            ReadOptions { cap: READ_CAP, trust: Trust::RootOrHomeOwner, stop_at_cap: true };
        let contents = gg_fs::read_with(path, &options).ok()?;
        Self::from_first_line(&String::from_utf8_lossy(&contents))
    }

    /// Returns the first line of `contents` that is not blank, if any.
    fn from_first_line(contents: &str) -> Option<Self> {
        let line = contents.lines().map(str::trim).find(|line| !line.is_empty())?;
        Some(Self(line.to_owned()))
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
    #[cfg(unix)]
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;
    #[cfg(unix)]
    use std::process::Command;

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
        blank_lines_first = { "\n  \nhello\nworld\n", Some("hello") },
        uninitialized = { "uninitialized\n", Some("uninitialized") },
        all_zero = { "00000000000000000000000000000000\n", Some("00000000000000000000000000000000") },
        empty = { "", None },
        blank = { "  \n\n  \n", None },
    )]
    fn identifier_is_the_first_line_that_is_not_blank(contents: &str, expected: Option<&str>) {
        assert_eq!(MachineId::from_first_line(contents), expected.map(MachineId::from));
    }

    /// GIVEN a home directory without an identifier file
    /// WHEN the identifier is read from the file
    /// THEN the file is created with a random identifier that has the fixed
    /// suffix
    #[test]
    fn missing_file_is_created() {
        let home = TempDir::new("machine_id").unwrap();

        let id = MachineId::from_file(&locations(&home), User::current().uid);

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

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert_eq!(id, MachineId::from(ID));
    }

    /// GIVEN an identifier file that is larger than the read cap
    /// WHEN the identifier is read from the file
    /// THEN it is the stored identifier and the file is kept
    #[test]
    fn identifier_of_a_large_file_is_returned() {
        let home = TempDir::new("machine_id").unwrap();
        let contents = format!("{ID}\n{}", "x".repeat(2 * READ_CAP as usize));
        store(&home, &contents);

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert_eq!(id, MachineId::from(ID));
        assert_eq!(fs::read_to_string(file(&home)).unwrap(), contents);
    }

    /// GIVEN a home directory without an identifier file
    /// WHEN the identifier is read from the file twice
    /// THEN both reads return the same identifier
    #[test]
    fn created_identifier_is_kept() {
        let home = TempDir::new("machine_id").unwrap();
        let locations = locations(&home);

        let first = MachineId::from_file(&locations, User::current().uid);
        let second = MachineId::from_file(&locations, User::current().uid);

        assert_eq!(first, second);
    }

    /// GIVEN a blank identifier file
    /// WHEN the identifier is read from the file
    /// THEN the file is replaced with a new identifier
    #[test]
    fn blank_file_is_replaced() {
        let home = TempDir::new("machine_id").unwrap();
        store(&home, "\n  \n");

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert_eq!(fs::read_to_string(file(&home)).unwrap(), format!("{id}\n"));
    }

    /// GIVEN a home path that is a file, so no directory can be created in it
    /// WHEN the identifier is read from the file
    /// THEN a new identifier is returned and nothing is written
    #[test]
    fn unwritable_directory_gives_a_new_identifier() {
        let home = TempDir::new("machine_id").unwrap();
        fs::write(home.path().join(".ggshield"), "block").unwrap();

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert!(id.as_str().ends_with("91790a7d1a0"));
        assert_eq!(fs::read_to_string(home.path().join(".ggshield")).unwrap(), "block");
    }

    /// GIVEN an identifier file that the group or other users can write
    /// WHEN the identifier is read from the file
    /// THEN the file is replaced with a new identifier that only the owner
    /// can write
    #[cfg(unix)]
    #[parameterized(
        world_writable = { 0o666 },
        group_writable = { 0o660 },
        group_writable_only = { 0o620 },
    )]
    fn file_writable_by_others_is_replaced(mode: u32) {
        let home = TempDir::new("machine_id").unwrap();
        store(&home, "attacker-planted\n");
        fs::set_permissions(file(&home), fs::Permissions::from_mode(mode)).unwrap();

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert_ne!(id, MachineId::from("attacker-planted"));
        assert_eq!(fs::read_to_string(file(&home)).unwrap(), format!("{id}\n"));
        assert_eq!(fs::metadata(file(&home)).unwrap().permissions().mode() & 0o777, 0o644);
    }

    /// GIVEN a blank identifier file that another user owns
    /// WHEN the identifier is read from the file
    /// THEN a new identifier is returned and the file is left untouched
    #[cfg(unix)]
    #[test]
    fn file_of_another_user_is_left_untouched() {
        let home = TempDir::new("machine_id").unwrap();
        store(&home, "\n");
        fs::set_permissions(file(&home), fs::Permissions::from_mode(0o600)).unwrap();
        let other_uid = User::current().uid.map(|uid| uid + 1);

        let id = MachineId::from_file(&locations(&home), other_uid);

        assert!(id.as_str().ends_with("91790a7d1a0"));
        assert_eq!(fs::read_to_string(file(&home)).unwrap(), "\n");
        assert_eq!(fs::metadata(file(&home)).unwrap().permissions().mode() & 0o777, 0o600);
    }

    /// GIVEN a symbolic link in place of the identifier file
    /// WHEN the identifier is read from the file
    /// THEN the link is replaced with a file, and its target is unchanged
    #[cfg(unix)]
    #[test]
    fn symbolic_link_is_replaced() {
        let home = TempDir::new("machine_id").unwrap();
        let target = home.path().join("target");
        fs::write(&target, "via-symlink\n").unwrap();
        fs::create_dir(home.path().join(".ggshield")).unwrap();
        symlink(&target, file(&home)).unwrap();

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert_ne!(id, MachineId::from("via-symlink"));
        assert!(!file(&home).is_symlink());
        assert_eq!(fs::read_to_string(file(&home)).unwrap(), format!("{id}\n"));
        assert_eq!(fs::read_to_string(target).unwrap(), "via-symlink\n");
    }

    /// GIVEN a named pipe in place of the identifier file
    /// WHEN the identifier is read from the file
    /// THEN the read does not block, and the pipe is replaced with a file
    #[cfg(unix)]
    #[test]
    fn named_pipe_is_replaced() {
        let home = TempDir::new("machine_id").unwrap();
        fs::create_dir(home.path().join(".ggshield")).unwrap();
        let status = Command::new("mkfifo").arg(file(&home)).status().unwrap();
        assert!(status.success());

        let id = MachineId::from_file(&locations(&home), User::current().uid);

        assert_eq!(fs::read_to_string(file(&home)).unwrap(), format!("{id}\n"));
    }
}
