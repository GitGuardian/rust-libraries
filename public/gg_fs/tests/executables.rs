mod support;

use std::env::{current_dir, join_paths, set_current_dir};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gg_fs::paths::canonicalize;
use gg_fs::{Cause, FindOptions, find_executable_with};
use support::Scratch;

const NAME: &str = if cfg!(windows) { "tool.exe" } else { "tool" };

fn executable(scratch: &Scratch, directory: &str) -> PathBuf {
    let path = scratch.write(&format!("{directory}/{NAME}"), "");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

fn searching(directories: &[&Path]) -> FindOptions {
    FindOptions { path: Some(join_paths(directories).unwrap()) }
}

/// GIVEN a directory without the program and two directories with it
/// WHEN the program is looked up
/// THEN the one in the first directory that holds it is returned
#[test]
fn the_first_executable_in_path_order_is_found() {
    let scratch = Scratch::new();
    let empty = scratch.dir("empty");
    let first = executable(&scratch, "first");
    let second = executable(&scratch, "second");
    let directories = [empty.as_path(), first.parent().unwrap(), second.parent().unwrap()];

    let found = find_executable_with("tool", &searching(&directories)).unwrap();

    assert_eq!(canonicalize(found).unwrap(), canonicalize(first).unwrap());
}

/// GIVEN a file named as the program without execute permission, before the
/// program
/// WHEN the program is looked up
/// THEN the file is skipped
#[cfg(unix)]
#[test]
fn a_file_without_execute_permission_is_skipped() {
    let scratch = Scratch::new();
    let plain = scratch.write("plain/tool", "");
    let program = executable(&scratch, "bin");

    let found = find_executable_with(
        "tool",
        &searching(&[plain.parent().unwrap(), program.parent().unwrap()]),
    )
    .unwrap();

    assert_eq!(found, program);
}

/// GIVEN the program in the current directory only
/// WHEN it is looked up with an empty entry, and with an entry naming the
/// current directory
/// THEN only the entry naming the current directory finds it
#[test]
fn the_current_directory_is_searched_only_when_named() {
    let scratch = Scratch::new();
    let program = executable(&scratch, "work");
    let other = scratch.dir("other");
    let original = current_dir().unwrap();
    set_current_dir(program.parent().unwrap()).unwrap();

    let skipped = find_executable_with("tool", &searching(&[Path::new(""), &other]));
    let found = find_executable_with("tool", &searching(&[Path::new(".")]));
    set_current_dir(original).unwrap();

    assert_eq!(skipped.unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(canonicalize(found.unwrap()).unwrap(), canonicalize(program).unwrap());
}

/// GIVEN a name with a directory part
/// WHEN it is looked up
/// THEN it is rejected as an invalid path
#[test]
fn a_name_with_a_directory_is_rejected() {
    let scratch = Scratch::new();
    executable(&scratch, "bin");

    for name in ["bin/tool", "./bin/tool", ""] {
        let err = find_executable_with(name, &searching(&[scratch.root()])).unwrap_err();

        assert!(matches!(err.cause(), Cause::InvalidPath(_)), "{name}: {err}");
    }
}

/// GIVEN a program with an extension of `PATHEXT`
/// WHEN it is looked up with and without the extension
/// THEN both find it
#[cfg(windows)]
#[test]
fn a_windows_program_is_found_with_or_without_its_extension() {
    let scratch = Scratch::new();
    let program = executable(&scratch, "bin");
    let options = searching(&[program.parent().unwrap()]);

    let program = canonicalize(program).unwrap();

    for name in ["tool", "tool.exe"] {
        let found = find_executable_with(name, &options).unwrap();

        assert_eq!(canonicalize(found).unwrap(), program, "{name}");
    }
}
