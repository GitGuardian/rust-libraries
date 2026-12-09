use std::env;
use std::path::PathBuf;

#[cfg_attr(unix, path = "user/unix.rs")]
#[cfg_attr(windows, path = "user/windows.rs")]
mod imp;

const NAME_VARIABLES: [&str; 4] = ["LOGNAME", "USER", "LNAME", "USERNAME"];
const UNKNOWN_NAME: &str = "unknown";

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

    /// Returns the name of the user that runs the process: the first non-empty
    /// variable among `LOGNAME`, `USER`, `LNAME` and `USERNAME`, else the account
    /// name of the real user, else the login name on Unix, else `unknown`.
    pub fn current_name() -> String {
        NAME_VARIABLES
            .into_iter()
            .filter_map(env::var_os)
            .find(|value| !value.is_empty())
            .map(|value| value.to_string_lossy().into_owned())
            .or_else(imp::current_name)
            .unwrap_or_else(|| UNKNOWN_NAME.to_owned())
    }

    /// Returns the account with the login name `name`, or `None` if there is
    /// none. On Windows the name is compared, ignoring case, with the names of
    /// [`User::all`].
    pub fn from_name(name: &str) -> Option<Self> {
        imp::from_name(name)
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
    use std::process::Command;

    use yare::parameterized;

    use super::*;

    const PRINT_ENV: &str = "GG_MACHINE_INFO_TEST_PRINT_NAME";
    const MARKER: &str = "printed name: ";

    fn current_name_with(variables: &[(&str, &str)]) -> String {
        let mut command = Command::new(env::current_exe().unwrap());
        command
            .args(["--exact", "user::tests::print_current_name", "--nocapture"])
            .arg("--test-threads=1")
            .env(PRINT_ENV, "1");
        for variable in NAME_VARIABLES {
            command.env_remove(variable);
        }
        command.envs(variables.iter().copied());
        let stdout = String::from_utf8(command.output().unwrap().stdout).unwrap();
        let printed = stdout.lines().find_map(|line| line.split_once(MARKER));
        printed.map(|(_, name)| name.to_owned()).unwrap()
    }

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

    /// GIVEN a login name that no account has
    /// WHEN the account is looked up
    /// THEN there is none
    #[test]
    fn unknown_name_is_not_found() {
        assert_eq!(User::from_name("gg-machine-info-no-such-user"), None);
    }

    /// GIVEN the variable that asks for it, in a child process
    /// WHEN this test runs
    /// THEN it prints the name of the current user; as a regular test it does
    /// nothing
    #[test]
    fn print_current_name() {
        if env::var_os(PRINT_ENV).is_some() {
            println!("{MARKER}{}", User::current_name());
        }
    }

    /// GIVEN some of the name variables
    /// WHEN the name of the current user is read
    /// THEN it is the first variable that is not empty, unchanged
    #[parameterized(
        all = { &[("LOGNAME", "from-logname"), ("USER", "from-user"), ("LNAME", "from-lname"), ("USERNAME", "from-username")], "from-logname" },
        empty_logname = { &[("LOGNAME", ""), ("USER", "from-user"), ("USERNAME", "from-username")], "from-user" },
        lname = { &[("LNAME", "from-lname"), ("USERNAME", "from-username")], "from-lname" },
        username = { &[("USERNAME", "from-username")], "from-username" },
        padded = { &[("USER", " padded ")], " padded " },
    )]
    fn name_is_the_first_variable_that_is_not_empty(variables: &[(&str, &str)], expected: &str) {
        assert_eq!(current_name_with(variables), expected);
    }

    /// GIVEN none of the name variables
    /// WHEN the name of the current user is read
    /// THEN it is the name of the account that runs the process
    #[test]
    fn name_without_variables_is_the_account_name() {
        assert_eq!(current_name_with(&[]), User::current().name.unwrap());
    }
}
