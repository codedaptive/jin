use super::pinning_files;
use crate::pinning_files_for;

#[test]
fn names_the_interpreter_pin_and_the_lock_files_and_the_registry_gives_them() {
    let expected: &[&str] = &[
        ".python-version",
        "requirements.txt",
        "poetry.lock",
        "uv.lock",
        "Pipfile.lock",
        "pdm.lock",
        "requirements.lock",
        "requirements-dev.lock",
    ];
    assert_eq!(pinning_files(), expected);
    assert_eq!(pinning_files_for(Some("pytest")), expected);
}
