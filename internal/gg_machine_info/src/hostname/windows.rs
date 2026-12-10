use std::env;

use windows_sys::Win32::System::SystemInformation::{
    ComputerNamePhysicalDnsHostname, GetComputerNameExW,
};

use super::Hostname;

pub(super) fn current() -> Option<Hostname> {
    let computer_name = env::var_os("COMPUTERNAME").unwrap_or_default();
    let computer_name = computer_name.to_string_lossy();
    let computer_name = computer_name.trim();
    if !computer_name.is_empty() {
        return Some(Hostname(computer_name.to_owned()));
    }
    let mut buffer = [0u16; 256];
    let mut length = 256;
    // SAFETY: `length` is the length of the buffer.
    let found = unsafe {
        GetComputerNameExW(ComputerNamePhysicalDnsHostname, buffer.as_mut_ptr(), &mut length)
    };
    if found == 0 {
        return None;
    }
    let name = buffer.get(..usize::try_from(length).ok()?)?;
    Some(Hostname(String::from_utf16_lossy(name)))
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use yare::parameterized;

    use super::*;

    const PRINT_ENV: &str = "GG_MACHINE_INFO_TEST_PRINT_HOSTNAME";
    const MARKER: &str = "printed hostname: ";

    /// GIVEN the variable that asks for it, in a child process
    /// WHEN this test runs
    /// THEN it prints the hostname; as a regular test it does nothing
    #[test]
    fn print_hostname() {
        if env::var_os(PRINT_ENV).is_some() {
            println!("{MARKER}{}", current().map(|hostname| hostname.0).unwrap_or_default());
        }
    }

    fn hostname_with(computer_name: Option<&str>) -> String {
        let mut command = Command::new(env::current_exe().unwrap());
        command
            .args(["--exact", "hostname::imp::tests::print_hostname", "--nocapture"])
            .arg("--test-threads=1")
            .env(PRINT_ENV, "1")
            .env_remove("COMPUTERNAME");
        if let Some(computer_name) = computer_name {
            command.env("COMPUTERNAME", computer_name);
        }
        let stdout = String::from_utf8(command.output().unwrap().stdout).unwrap();
        let printed = stdout.lines().find_map(|line| line.split_once(MARKER));
        printed.map(|(_, hostname)| hostname.to_owned()).unwrap()
    }

    /// GIVEN a `COMPUTERNAME` variable that is not blank
    /// WHEN the hostname is read
    /// THEN it is the variable without surrounding spaces
    #[parameterized(
        plain = { "WINBOX", "WINBOX" },
        padded = { "  build-host-7 \t", "build-host-7" },
    )]
    fn hostname_is_the_computer_name_variable(computer_name: &str, expected: &str) {
        assert_eq!(hostname_with(Some(computer_name)), expected);
    }

    /// GIVEN no `COMPUTERNAME` variable, or a blank one
    /// WHEN the hostname is read
    /// THEN it is the name that the `hostname` command prints
    #[parameterized(
        missing = { None },
        empty = { Some("") },
        blank = { Some("  ") },
    )]
    fn hostname_without_computer_name_is_the_dns_name(computer_name: Option<&str>) {
        let output = Command::new("hostname").output().unwrap();
        let expected = String::from_utf8(output.stdout).unwrap();

        assert_eq!(hostname_with(computer_name), expected.trim());
    }
}
