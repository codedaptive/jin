use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::command_for::command_for;
use crate::Cmd;

#[test]
fn program_and_args_are_passed_as_given() {
    let cmd = Cmd { args: vec!["-c".into(), "echo a b".into()], ..Cmd::new("procio-no-such-program") };
    let command = command_for(&cmd, None, &[], false);
    assert_eq!(command.get_program(), OsStr::new("procio-no-such-program"));
    let args: Vec<&OsStr> = command.get_args().collect();
    assert_eq!(args, [OsStr::new("-c"), OsStr::new("echo a b")]);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let raw = OsStr::from_bytes(b"/opt/\xffbin/cargo");
        assert_eq!(command_for(&Cmd::new(raw), None, &[], false).get_program().as_bytes(), b"/opt/\xffbin/cargo");
    }
}

#[test]
fn cwd_is_set_only_when_given() {
    assert_eq!(command_for(&Cmd::new("ls"), None, &[], false).get_current_dir(), None);
    let cmd = Cmd { cwd: Some(PathBuf::from("/some/folder")), ..Cmd::new("ls") };
    assert_eq!(command_for(&cmd, None, &[], false).get_current_dir(), Some(Path::new("/some/folder")));
}

#[test]
fn env_remove_comes_before_env_so_a_name_in_both_keeps_its_value() {
    let cmd = Cmd {
        env: vec![("KEEP".into(), "1".into()), ("BOTH".into(), "2".into())],
        env_remove: vec!["GONE".into(), "BOTH".into()],
        ..Cmd::new("env")
    };
    let mut envs: Vec<(OsString, Option<OsString>)> = command_for(&cmd, None, &[], false)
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

fn pairs(list: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    list.iter().map(|(name, value)| (name.into(), value.into())).collect()
}

// `get_envs` lists only the variables set or removed explicitly: it does not show `env_clear`, so the clear itself is
// proved by `tests/run_clean_env.rs`. What it can show is which variables are set and with which value, so each row
// checks that nothing beyond kept, extra and `cmd.env` is set and which step wins a shared name.
#[test]
fn kept_then_extra_then_cmd_env_set_the_environment() {
    for (name, kept, extra, own, expected) in [
        (
            "kept, extra and own are all set",
            Some(pairs(&[("PATH", "/bin")])),
            pairs(&[("HOME", "/s/h")]),
            pairs(&[("OWN", "1")]),
            vec![("HOME", "/s/h"), ("OWN", "1"), ("PATH", "/bin")],
        ),
        (
            "extra wins over kept",
            Some(pairs(&[("HOME", "/user")])),
            pairs(&[("HOME", "/s/h")]),
            vec![],
            vec![("HOME", "/s/h")],
        ),
        (
            "cmd.env wins over extra",
            None,
            pairs(&[("TMPDIR", "/s/h/tmp")]),
            pairs(&[("TMPDIR", "/own")]),
            vec![("TMPDIR", "/own")],
        ),
        ("no kept and no extra sets nothing", None, vec![], vec![], vec![]),
    ] {
        let cmd = Cmd { env: own, ..Cmd::new("env") };
        let mut envs: Vec<(OsString, Option<OsString>)> = command_for(&cmd, kept.as_deref(), &extra, false)
            .get_envs()
            .map(|(name, value)| (name.to_owned(), value.map(OsStr::to_owned)))
            .collect();
        envs.sort();
        let expected: Vec<(OsString, Option<OsString>)> =
            expected.into_iter().map(|(name, value)| (name.into(), Some(value.into()))).collect();
        assert_eq!(envs, expected, "{name}");
    }
}
