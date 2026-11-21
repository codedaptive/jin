use std::io::{Error, ErrorKind};
use std::path::PathBuf;

use crate::outcome::Outcome;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::Cmd;

const MISSING: &str = "/tensile-procio-unit-test-no-such-folder/inner";

#[test]
fn not_found_with_no_cwd_is_not_installed() {
    let error = Error::from(ErrorKind::NotFound);
    assert_eq!(spawn_error_outcome(&Cmd::new("no-such-tool"), &error), Outcome::NotInstalled);
}

#[test]
fn not_found_with_an_existing_cwd_is_not_installed() {
    let cmd = Cmd { cwd: Some(std::env::temp_dir()), ..Cmd::new("no-such-tool") };
    assert_eq!(spawn_error_outcome(&cmd, &Error::from(ErrorKind::NotFound)), Outcome::NotInstalled);
}

#[test]
fn not_found_with_a_missing_cwd_names_the_folder() {
    let cmd = Cmd { cwd: Some(PathBuf::from(MISSING)), ..Cmd::new("sh") };
    assert_eq!(
        spawn_error_outcome(&cmd, &Error::from(ErrorKind::NotFound)),
        Outcome::CouldNotStart {
            reason: "the working folder /tensile-procio-unit-test-no-such-folder/inner does not exist".to_owned()
        }
    );
}

#[test]
fn any_other_error_names_the_program_and_the_error() {
    let error = Error::new(ErrorKind::PermissionDenied, "no access");
    assert_eq!(
        spawn_error_outcome(&Cmd::new("./tool"), &error),
        Outcome::CouldNotStart { reason: "could not start ./tool: no access".to_owned() }
    );
}
