use std::collections::HashMap;

use super::OperatingSystem;

const PATHS: [&str; 2] = ["/etc/os-release", "/usr/lib/os-release"];

pub(super) fn current() -> OperatingSystem {
    let contents =
        PATHS.iter().find_map(|path| gg_fs::read_to_string(path).ok()).unwrap_or_default();
    OperatingSystem::from_os_release(&contents)
}

impl OperatingSystem {
    fn from_os_release(contents: &str) -> Self {
        let fields: HashMap<&str, &str> = contents
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim(), value.trim().trim_matches(['"', '\''])))
            .filter(|(_, value)| !value.is_empty())
            .collect();
        Self {
            id: fields.get("ID").map_or_else(|| "linux".to_owned(), |id| (*id).to_owned()),
            name: fields.get("PRETTY_NAME").map(|name| (*name).to_owned()),
            version: fields.get("VERSION_ID").map(|version| (*version).to_owned()),
            build: None,
            codename: fields.get("VERSION_CODENAME").map(|codename| (*codename).to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use yare::parameterized;

    use super::*;

    const UBUNTU: &str = "PRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\n\
                          VERSION_CODENAME=noble\nID=ubuntu\nID_LIKE=debian\n";
    const SINGLE_QUOTES: &str = "ID='rhel'\nVERSION_ID='9.4'\n";
    const ROLLING: &str = "# rolling release\nID=arch\nPRETTY_NAME=\"Arch Linux\"\nVERSION_ID=\n";

    /// GIVEN the contents of an `os-release` file
    /// WHEN the operating system is read from them
    /// THEN it has the values of the file without quotes, and `linux` as the
    /// identifier if the file has none
    #[parameterized(
        ubuntu = { UBUNTU, "ubuntu", Some("Ubuntu 24.04.1 LTS"), Some("24.04"), Some("noble") },
        single_quotes = { SINGLE_QUOTES, "rhel", None, Some("9.4"), None },
        rolling = { ROLLING, "arch", Some("Arch Linux"), None, None },
        empty = { "", "linux", None, None, None },
    )]
    fn operating_system_is_read_from_os_release(
        contents: &str,
        id: &str,
        name: Option<&str>,
        version: Option<&str>,
        codename: Option<&str>,
    ) {
        let expected = OperatingSystem {
            id: id.to_owned(),
            name: name.map(str::to_owned),
            version: version.map(str::to_owned),
            build: None,
            codename: codename.map(str::to_owned),
        };

        assert_eq!(OperatingSystem::from_os_release(contents), expected);
    }
}
