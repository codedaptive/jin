use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::command_for::command_for;
use crate::Cmd;

#[test]
fn program_and_args_are_passed_as_given() {
    let cmd = Cmd { args: vec!["-c".into(), "echo a b".into()], ..Cmd::new("sh") };
    let command = command_for(&cmd);
    assert_eq!(command.get_program(), OsStr::new("sh"));
    let args: Vec<&OsStr> = command.get_args().collect();
    assert_eq!(args, [OsStr::new("-c"), OsStr::new("echo a b")]);
}

#[test]
fn cwd_is_set_only_when_given() {
    assert_eq!(command_for(&Cmd::new("ls")).get_current_dir(), None);
    let cmd = Cmd { cwd: Some(PathBuf::from("/some/folder")), ..Cmd::new("ls") };
    assert_eq!(command_for(&cmd).get_current_dir(), Some(Path::new("/some/folder")));
}

#[test]
fn env_remove_comes_before_env_so_a_name_in_both_keeps_its_value() {
    let cmd = Cmd {
        env: vec![("KEEP".into(), "1".into()), ("BOTH".into(), "2".into())],
        env_remove: vec!["GONE".into(), "BOTH".into()],
        ..Cmd::new("env")
    };
    let mut envs: Vec<(OsString, Option<OsString>)> = command_for(&cmd)
        .get_envs()
        .map(|(name, value)| (name.to_owned(), value.map(OsStr::to_owned)))
        .collect();
    envs.sort();
    assert_eq!(
        envs,
        [
            ("BOTH".into(), Some("2".into())),
            ("GONE".into(), None),
            ("KEEP".into(), Some("1".into())),
        ]
    );
}
