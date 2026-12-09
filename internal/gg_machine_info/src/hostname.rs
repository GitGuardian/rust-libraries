use std::fmt;

#[cfg_attr(unix, path = "hostname/unix.rs")]
#[cfg_attr(windows, path = "hostname/windows.rs")]
mod imp;

/// The hostname of a machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hostname(String);

impl Hostname {
    /// Returns the hostname of this machine, or `None` if it cannot be
    /// determined. On Windows it is the `COMPUTERNAME` variable, without
    /// surrounding spaces, when that is not blank.
    pub fn current() -> Option<Self> {
        imp::current().filter(|hostname| !hostname.0.is_empty())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for Hostname {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for Hostname {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl fmt::Display for Hostname {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::process::Command;

    use super::*;

    /// GIVEN this machine
    /// WHEN the hostname is read
    /// THEN it is the name that the `hostname` command prints
    #[test]
    fn hostname_is_the_name_of_this_machine() {
        let output = Command::new("hostname").output().unwrap();
        let expected = String::from_utf8(output.stdout).unwrap();

        assert_eq!(Hostname::current(), Some(Hostname::from(expected.trim())));
    }
}
