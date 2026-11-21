use std::ffi::OsString;

use tempfile::tempdir;

use super::test_repo::repo_with;
use super::{git_command, run_git};
use crate::entries::EntriesError;

#[test]
fn exit_zero_gives_stdout() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "hello\n")]);
    let cmd = git_command(dir.path(), vec![OsString::from("show"), OsString::from("HEAD:a.txt")]);
    assert_eq!(run_git(&cmd).unwrap(), b"hello\n".to_vec());
}

#[test]
fn non_zero_exit_names_args_code_and_stderr() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("a.txt", "hello\n")]);
    let cmd = git_command(dir.path(), vec![OsString::from("show"), OsString::from("HEAD:missing.txt")]);
    let Err(EntriesError::Git(message)) = run_git(&cmd) else { panic!("expected a git error") };
    let prefix = format!("git -C {} show HEAD:missing.txt: exit 128: fatal: ", dir.path().display());
    assert!(message.starts_with(&prefix), "{message}");
    assert!(message.contains("missing.txt"), "{message}");
}

#[test]
fn a_program_that_cannot_start_is_a_git_error() {
    let cmd = procio::Cmd::new("tensile-no-such-program-anywhere");
    assert!(matches!(run_git(&cmd), Err(EntriesError::Git(_))));
}
