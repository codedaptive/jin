use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::resolve_program::resolve_program;
use crate::Cmd;

#[test]
fn resolve_program_cases() {
    let a = std::env::join_paths(["a"]).unwrap();
    let b = std::env::join_paths(["b"]).unwrap();
    let c = std::env::join_paths(["c"]).unwrap();
    let (a, b, c) = (a.to_str().unwrap(), b.to_str().unwrap(), c.to_str().unwrap());
    let found = &["a/npm", "a/npm.CMD", "b/npm.CMD", "c/npm.CMD"][..];
    type Vars<'a> = &'a [(&'a str, &'a str)];
    type Case<'a> = (&'a str, Option<&'a str>, Option<&'a str>, Option<Vars<'a>>, Vars<'a>,
                     &'a [&'a str], Vars<'a>, &'a [&'a str], Option<&'a str>);
    let cases: &[Case<'_>] = &[
        ("inherited, no bare candidate", Some(a), Some(".EXE;.CMD"), None, &[], &[], &[], found, Some("a/npm.CMD")),
        ("command PATH", Some(a), Some(".EXE;.CMD"), None, &[], &[], &[("PATH", b)], found, Some("b/npm.CMD")),
        ("command Path case", Some(a), Some(".EXE;.CMD"), None, &[], &[], &[("Path", b)], found, Some("b/npm.CMD")),
        ("removed PATH", Some(a), Some(".EXE;.CMD"), None, &[], &["PATH"], &[], found, None),
        ("extra PATH", Some(a), Some(".EXE;.CMD"), None, &[("PATH", b)], &[], &[], found, Some("b/npm.CMD")),
        ("command beats extra", Some(a), Some(".EXE;.CMD"), None, &[("PATH", b)], &[], &[("PATH", c)], found, Some("c/npm.CMD")),
        ("kept replaces inherited", Some(a), Some(".EXE;.CMD"), Some(&[("PATH", b)]), &[], &[], &[], found, Some("b/npm.CMD")),
        ("kept without PATH", Some(a), Some(".EXE;.CMD"), Some(&[]), &[], &[], &[], found, None),
        ("inherited PATHEXT fallback", Some(a), Some(".EXE"), Some(&[("PATH", b)]), &[], &[], &[], found, None),
        ("default PATHEXT", Some(a), None, None, &[], &[], &[], &["a/npm.BAT"], Some("a/npm.BAT")),
        ("nothing exists", Some(a), Some(".EXE;.CMD"), None, &[], &[], &[], &[], None),
        ("set after removal", Some(a), Some(".EXE;.CMD"), None, &[("PATH", b)], &["path"], &[("Path", c)], found, Some("c/npm.CMD")),
        ("last command entry wins", Some(a), Some(".EXE;.CMD"), None, &[], &[], &[("PATH", b), ("Path", c)], found, Some("c/npm.CMD")),
        ("command PATHEXT wins", Some(a), Some(".EXE;.CMD"), None, &[], &[], &[("PATHEXT", ".BAT")], &["a/npm.CMD", "a/npm.BAT"], Some("a/npm.BAT")),
    ];
    let vars = |pairs: Vars<'_>| -> Vec<(OsString, OsString)> {
        pairs.iter().map(|(k, v)| (OsString::from(k), OsString::from(v))).collect()
    };
    for (label, inherited_path, inherited_ext, kept, extra, remove, env, exists, expected) in cases {
        let cmd = Cmd {
            env: vars(env),
            env_remove: remove.iter().map(OsString::from).collect(),
            ..Cmd::new("npm")
        };
        let kept = kept.map(vars);
        let actual = resolve_program(&cmd, kept.as_deref(), &vars(extra), |name: &OsStr| {
            if name.eq_ignore_ascii_case(OsStr::new("PATH")) {
                inherited_path.map(OsString::from)
            } else if name.eq_ignore_ascii_case(OsStr::new("PATHEXT")) {
                inherited_ext.map(OsString::from)
            } else {
                None
            }
        }, |path| exists.iter().any(|candidate| path == Path::new(candidate)));
        assert_eq!(actual, expected.map(PathBuf::from), "{label}");
    }
}

#[test]
fn resolve_program_cwd_cases() {
    let cwd = std::env::temp_dir().join("w");
    let relative = format!("sub{}tool", std::path::MAIN_SEPARATOR);
    let relative_cmd = Path::new("sub").join("tool.CMD");
    let absolute = std::env::temp_dir().join("abs").join("tool");
    let absolute_cmd = std::env::temp_dir().join("abs").join("tool.CMD");
    let path_cmd = Path::new("a").join("npm.CMD");
    let cases = [
        ("relative with separator and cwd", OsString::from(&relative), Some(cwd.clone()),
            vec![cwd.join("sub").join("tool.CMD"), relative_cmd.clone()], Some(cwd.join("sub").join("tool.CMD"))),
        ("relative with separator and cwd, file only at the unplaced path", OsString::from(&relative),
            Some(cwd.clone()), vec![relative_cmd.clone()], None),
        ("absolute program and cwd", absolute.into_os_string(), Some(cwd.clone()),
            vec![absolute_cmd.clone()], Some(absolute_cmd)),
        ("bare name and cwd", OsString::from("npm"), Some(cwd.clone()),
            vec![path_cmd.clone(), cwd.join("npm.CMD")], Some(path_cmd)),
        ("separator without cwd", OsString::from(relative), None,
            vec![relative_cmd.clone()], Some(relative_cmd)),
    ];
    for (label, program, cwd, exists, expected) in cases {
        let cmd = Cmd { cwd, ..Cmd::new(program) };
        let actual = resolve_program(&cmd, None, &[], |name| {
            if name.eq_ignore_ascii_case(OsStr::new("PATH")) {
                Some(OsString::from("a"))
            } else if name.eq_ignore_ascii_case(OsStr::new("PATHEXT")) {
                Some(OsString::from(".CMD"))
            } else {
                None
            }
        }, |path| exists.iter().any(|candidate| path == candidate));
        assert_eq!(actual, expected, "{label}");
    }
}
