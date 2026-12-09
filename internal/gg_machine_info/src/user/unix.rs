use std::collections::HashSet;
use std::ffi::{CStr, CString, OsStr, c_char, c_int};
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr;
use std::sync::Mutex;

use super::User;

const BUFFER_LENGTH: usize = 16 * 1024;
const LOGIN_NAME_LENGTH: usize = 256;

static LISTING: Mutex<()> = Mutex::new(());

unsafe extern "C" {
    fn getlogin_r(name: *mut c_char, size: libc::size_t) -> c_int;
}

impl User {
    /// Returns the account with the id `uid`, or `None` if there is none.
    /// Available on Unix only.
    pub fn from_uid(uid: u32) -> Option<Self> {
        let mut entry = MaybeUninit::<libc::passwd>::uninit();
        let mut buffer = vec![0 as c_char; BUFFER_LENGTH];
        let mut result = ptr::null_mut();
        // SAFETY: Each pointer is valid for writes, and the length passed is
        // the length of the buffer.
        let status = unsafe {
            libc::getpwuid_r(
                uid,
                entry.as_mut_ptr(),
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut result,
            )
        };
        if status != 0 || result.is_null() {
            return None;
        }
        // SAFETY: The call succeeded, so the entry is initialized and its
        // strings are in `buffer`, which is alive.
        Some(unsafe { Self::from_entry(entry.assume_init_ref()) })
    }

    /// Returns the account with the login name `name`, or `None` if there is
    /// none. Available on Unix only.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = CString::new(name).ok()?;
        let mut entry = MaybeUninit::<libc::passwd>::uninit();
        let mut buffer = vec![0 as c_char; BUFFER_LENGTH];
        let mut result = ptr::null_mut();
        // SAFETY: `name` is NUL-terminated, each pointer is valid for writes,
        // and the length passed is the length of the buffer.
        let status = unsafe {
            libc::getpwnam_r(
                name.as_ptr(),
                entry.as_mut_ptr(),
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut result,
            )
        };
        if status != 0 || result.is_null() {
            return None;
        }
        // SAFETY: The call succeeded, so the entry is initialized and its
        // strings are in `buffer`, which is alive.
        Some(unsafe { Self::from_entry(entry.assume_init_ref()) })
    }

    /// Returns the account that `entry` describes.
    ///
    /// # Safety
    ///
    /// Each string of `entry` must be null or point to a NUL-terminated string
    /// that is valid for the duration of the call.
    unsafe fn from_entry(entry: &libc::passwd) -> Self {
        // SAFETY: The caller guarantees the strings of `entry`.
        let (name, gecos, home, shell) = unsafe {
            (
                field(entry.pw_name),
                field(entry.pw_gecos),
                field(entry.pw_dir),
                field(entry.pw_shell),
            )
        };
        Self {
            name: name.map(|name| name.to_string_lossy().into_owned()),
            full_name: gecos
                .map(|gecos| {
                    gecos.to_string_lossy().split(',').next().unwrap_or_default().trim().to_owned()
                })
                .filter(|full_name| !full_name.is_empty()),
            uid: Some(entry.pw_uid),
            gid: Some(entry.pw_gid),
            home: home.map(|home| PathBuf::from(OsStr::from_bytes(home.to_bytes()))),
            shell: shell.map(|shell| PathBuf::from(OsStr::from_bytes(shell.to_bytes()))),
        }
    }
}

pub(super) fn current() -> User {
    // SAFETY: `geteuid` has no preconditions.
    let uid = unsafe { libc::geteuid() };
    User::from_uid(uid).unwrap_or(User {
        name: None,
        full_name: None,
        uid: Some(uid),
        gid: None,
        home: None,
        shell: None,
    })
}

pub(super) fn current_name() -> Option<String> {
    // SAFETY: `getuid` has no preconditions.
    let uid = unsafe { libc::getuid() };
    if let Some(name) = User::from_uid(uid).and_then(|user| user.name) {
        return Some(name);
    }
    let mut buffer = [0u8; LOGIN_NAME_LENGTH];
    // SAFETY: The length passed is the length of the buffer.
    let status = unsafe { getlogin_r(buffer.as_mut_ptr().cast(), buffer.len()) };
    if status != 0 {
        return None;
    }
    let name = CStr::from_bytes_until_nul(&buffer).ok()?;
    (!name.is_empty()).then(|| name.to_string_lossy().into_owned())
}

pub(super) fn all() -> Vec<User> {
    let _guard = LISTING.lock();
    let mut users = Vec::new();
    let mut seen = HashSet::new();
    // SAFETY: The lock keeps other threads of this crate away from the shared
    // listing state, and each entry is copied before the next call.
    unsafe {
        libc::setpwent();
        while let Some(entry) = libc::getpwent().as_ref() {
            let user = User::from_entry(entry);
            if seen.insert(user.clone()) {
                users.push(user);
            }
        }
        libc::endpwent();
    }
    users
}

pub(super) fn is_current_privileged() -> bool {
    // SAFETY: `geteuid` has no preconditions.
    unsafe { libc::geteuid() == 0 }
}

/// Returns the string at `pointer`, or `None` if it is null or empty.
///
/// # Safety
///
/// `pointer` must be null or point to a NUL-terminated string that is valid
/// for `'a`.
unsafe fn field<'a>(pointer: *const c_char) -> Option<&'a CStr> {
    if pointer.is_null() {
        return None;
    }
    // SAFETY: The caller guarantees a NUL-terminated string that is valid for
    // `'a`.
    let value = unsafe { CStr::from_ptr(pointer) };
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    fn id(flag: &str) -> String {
        let output = Command::new("id").arg(flag).output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// GIVEN the user that runs the test
    /// WHEN the current user is read
    /// THEN it has the name and the ids that `id` prints
    #[test]
    fn current_user_is_the_one_that_id_prints() {
        let current = User::current();

        assert_eq!(current.name, Some(id("-un")));
        assert_eq!(current.uid.map(|uid| uid.to_string()), Some(id("-u")));
        assert_eq!(current.gid.map(|gid| gid.to_string()), Some(id("-g")));
        assert_eq!(User::is_current_privileged(), id("-u") == "0");
    }

    /// GIVEN the user that runs the test
    /// WHEN the account is looked up by its id and by its name
    /// THEN both lookups return the current user
    #[test]
    fn current_user_is_found_by_uid_and_by_name() {
        let current = User::current();

        let by_uid = User::from_uid(current.uid.unwrap());
        let by_name = User::from_name(current.name.as_deref().unwrap());

        assert_eq!(by_uid, Some(current.clone()));
        assert_eq!(by_name, Some(current));
    }

    /// GIVEN a login name that no account has
    /// WHEN the account is looked up
    /// THEN there is none
    #[test]
    fn unknown_name_is_not_found() {
        assert_eq!(User::from_name("gg-machine-info-no-such-user"), None);
    }
}
