use std::ffi::OsString;

use gg_fs::locations::{Dir, Locations};
use windows_sys::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows_sys::Win32::System::WindowsProgramming::GetUserNameW;
use windows_sys::Win32::UI::Shell::IsUserAnAdmin;

use super::User;

pub(super) fn current() -> User {
    let mut name = [0u16; 257];
    let mut name_length = 257;
    // SAFETY: `name_length` is the length of the buffer.
    let has_name = unsafe { GetUserNameW(name.as_mut_ptr(), &mut name_length) } != 0;
    let mut full_name = [0u16; 1024];
    let mut full_name_length = 1024;
    // SAFETY: `full_name_length` is the length of the buffer.
    let has_full_name =
        unsafe { GetUserNameExW(NameDisplay, full_name.as_mut_ptr(), &mut full_name_length) } != 0;
    let name_length = usize::try_from(name_length).unwrap_or_default().saturating_sub(1);
    let full_name_length = usize::try_from(full_name_length).unwrap_or_default();
    User {
        name: name
            .get(..name_length)
            .filter(|name| has_name && !name.is_empty())
            .map(String::from_utf16_lossy),
        full_name: full_name
            .get(..full_name_length)
            .filter(|full_name| has_full_name && !full_name.is_empty())
            .map(String::from_utf16_lossy),
        uid: None,
        gid: None,
        home: Locations::from_env::<OsString, OsString>([]).dir(Dir::Home).ok(),
        shell: None,
    }
}

pub(super) fn current_name() -> Option<String> {
    current().name
}

pub(super) fn from_name(name: &str) -> Option<User> {
    let name = name.to_lowercase();
    all()
        .into_iter()
        .find(|user| user.name.as_ref().is_some_and(|candidate| candidate.to_lowercase() == name))
}

pub(super) fn all() -> Vec<User> {
    Locations::from_env::<OsString, OsString>([])
        .homes()
        .into_iter()
        .map(|home| User {
            name: home.file_name().map(|name| name.to_string_lossy().into_owned()),
            full_name: None,
            uid: None,
            gid: None,
            home: Some(home),
            shell: None,
        })
        .collect()
}

pub(super) fn is_current_privileged() -> bool {
    // SAFETY: `IsUserAnAdmin` has no preconditions.
    unsafe { IsUserAnAdmin() != 0 }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// GIVEN the user that runs the test
    /// WHEN the current user is read
    /// THEN it has the name that `whoami` prints after the domain
    #[test]
    fn current_user_is_the_one_that_whoami_prints() {
        let output = Command::new("whoami").output().unwrap();
        let expected = String::from_utf8(output.stdout).unwrap().trim().to_lowercase();

        let name = User::current().name.unwrap().to_lowercase();

        assert!(expected.ends_with(&format!(r"\{name}")), "{expected} and {name}");
    }

    /// GIVEN the user that runs the test
    /// WHEN the account is looked up by its name in upper case
    /// THEN it is the account with the home directory of that user
    #[test]
    fn current_user_is_found_by_name_ignoring_case() {
        let current = User::current();

        let found = User::from_name(&current.name.as_deref().unwrap().to_uppercase());

        assert_eq!(found.and_then(|user| user.home), current.home);
    }
}
