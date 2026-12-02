use std::path::PathBuf;

#[cfg_attr(unix, path = "user/unix.rs")]
#[cfg_attr(windows, path = "user/windows.rs")]
mod imp;

/// A user account of the operating system.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct User {
    /// The login name, if the account has one.
    pub name: Option<String>,
    /// The full name of the person, if the account records one.
    pub full_name: Option<String>,
    /// The numeric id of the account, on Unix.
    pub uid: Option<u32>,
    /// The numeric id of the primary group, on Unix.
    pub gid: Option<u32>,
    /// The home directory, if the account has one.
    pub home: Option<PathBuf>,
    /// The login shell, on Unix.
    pub shell: Option<PathBuf>,
}

impl User {
    /// Returns the user that the current process runs as.
    pub fn current() -> Self {
        imp::current()
    }

    /// Returns the user accounts of this machine.
    ///
    /// # Platform-specific behavior
    ///
    /// On Windows the accounts are the profile directories that the current user
    /// can read. Only `name` and `home` are set, and `name` is the name of the
    /// directory.
    pub fn all() -> Vec<Self> {
        imp::all()
    }

    /// Returns whether the current process runs as root or, on Windows, with
    /// administrator rights.
    pub fn is_current_privileged() -> bool {
        imp::is_current_privileged()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GIVEN the user that runs the test
    /// WHEN the accounts of the machine are listed
    /// THEN one of them has the home directory of that user
    #[test]
    fn current_user_is_listed() {
        let current = User::current();

        let users = User::all();

        assert!(current.home.is_some());
        assert!(users.iter().any(|user| user.home == current.home));
    }
}
