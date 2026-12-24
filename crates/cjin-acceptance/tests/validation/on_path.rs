// codechi:test validation

use std::env::{self, consts::EXE_SUFFIX};
use std::path::PathBuf;

pub(super) fn on_path(name: &str) -> PathBuf {
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join(format!("{name}{EXE_SUFFIX}")))
        .find(|path| path.is_file())
        .map(|path| std::path::absolute(path).unwrap())
        .unwrap_or_else(|| panic!("{name} not on PATH"))
}

#[test]
fn on_path_gives_an_absolute_program_or_says_it_is_missing() {
    let python = on_path("python3");
    assert!(python.is_absolute() && python.is_file(), "{python:?}");
    assert!(python.file_name().unwrap().to_str().unwrap().starts_with("python3"), "{python:?}");

    let missing = std::panic::catch_unwind(|| on_path("cjin-no-such-program")).unwrap_err();
    assert_eq!(missing.downcast_ref::<String>().unwrap(), "cjin-no-such-program not on PATH");
}
