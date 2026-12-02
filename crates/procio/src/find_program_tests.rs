use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::find_program::find_program;
use crate::Cmd;

#[test]
fn find_program_cases() {
    struct Case {
        label: &'static str,
        program: OsString,
        cwd: Option<PathBuf>,
        env: Vec<(OsString, OsString)>,
        pathext: Option<&'static str>,
        windows: bool,
        exists: Vec<PathBuf>,
        expected: Option<PathBuf>,
    }

    let cwd = std::env::temp_dir().join("w");
    // A relative command cwd is made absolute against the process's current folder.
    let relative_result = std::env::current_dir().unwrap().join("rel").join("x.sh");
    let windows_program = format!("sub{}x", std::path::MAIN_SEPARATOR);
    let windows_result = cwd.join("sub").join("x.CMD");
    let cases = [
        Case { label: "unix inherited PATH", program: "make".into(), cwd: None, env: vec![],
            pathext: None, windows: false, exists: vec!["a/make".into()], expected: Some("a/make".into()) },
        Case { label: "unix separator under cwd", program: "./x.sh".into(), cwd: Some(cwd.clone()), env: vec![],
            pathext: None, windows: false, exists: vec![cwd.join("x.sh")], expected: Some(cwd.join("x.sh")) },
        Case { label: "unix unjoined path is not used", program: "./x.sh".into(), cwd: Some(cwd.clone()), env: vec![],
            pathext: None, windows: false, exists: vec!["./x.sh".into()], expected: None },
        Case { label: "unix relative cwd becomes absolute", program: "./x.sh".into(), cwd: Some("rel".into()), env: vec![],
            pathext: None, windows: false, exists: vec![relative_result.clone()], expected: Some(relative_result) },
        Case { label: "unix missing", program: "make".into(), cwd: None, env: vec![],
            pathext: None, windows: false, exists: vec![], expected: None },
        Case { label: "unix PATH case is exact", program: "make".into(), cwd: None,
            env: vec![("Path".into(), "b".into())], pathext: None, windows: false,
            exists: vec!["a/make".into(), "b/make".into()], expected: Some("a/make".into()) },
        Case { label: "unix ignores PATHEXT", program: "make".into(), cwd: None, env: vec![],
            pathext: Some(".CMD"), windows: false, exists: vec!["a/make.CMD".into()], expected: None },
        Case { label: "unix relative PATH entry under cwd", program: "tool".into(), cwd: Some(cwd.clone()),
            env: vec![("PATH".into(), "bin".into())], pathext: None, windows: false,
            exists: vec![cwd.join("bin/tool")], expected: Some(cwd.join("bin/tool")) },
        Case { label: "unix relative PATH entry only under the parent", program: "tool".into(), cwd: Some(cwd.clone()),
            env: vec![("PATH".into(), "bin".into())], pathext: None, windows: false,
            exists: vec!["bin/tool".into()], expected: None },
        Case { label: "unix relative PATH entry without cwd", program: "tool".into(), cwd: None,
            env: vec![("PATH".into(), "bin".into())], pathext: None, windows: false,
            exists: vec!["bin/tool".into()], expected: Some("bin/tool".into()) },
        Case { label: "windows relative PATH entry is the parent's", program: "tool".into(), cwd: Some(cwd.clone()),
            env: vec![("PATH".into(), "bin".into())], pathext: Some(".CMD"), windows: true,
            exists: vec![std::env::current_dir().unwrap().join("bin").join("tool.CMD")],
            expected: Some(std::env::current_dir().unwrap().join("bin").join("tool.CMD")) },
        Case { label: "windows relative PATH entry is not under cwd", program: "tool".into(), cwd: Some(cwd.clone()),
            env: vec![("PATH".into(), "bin".into())], pathext: Some(".CMD"), windows: true,
            exists: vec![cwd.join("bin/tool.CMD")], expected: None },
        Case { label: "windows separator and PATHEXT", program: windows_program.into(), cwd: Some(cwd), env: vec![],
            pathext: Some(".CMD"), windows: true, exists: vec![windows_result.clone()], expected: Some(windows_result) },
    ];

    let mut failures = Vec::new();
    for case in cases {
        let cmd = Cmd { cwd: case.cwd, env: case.env, ..Cmd::new(case.program) };
        let actual = find_program(&cmd, None, &[], |name: &OsStr| {
            if name == OsStr::new("PATH") {
                Some(OsString::from("a"))
            } else if name == OsStr::new("PATHEXT") {
                case.pathext.map(OsString::from)
            } else {
                None
            }
        }, |path: &Path| case.exists.iter().any(|candidate| candidate == path), case.windows);
        if actual != case.expected {
            failures.push(format!("{}: left: {:?}, right: {:?}", case.label, actual, case.expected));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
