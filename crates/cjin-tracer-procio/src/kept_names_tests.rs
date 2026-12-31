// codechi:test zut
use crate::kept_names::{kept_names, WINDOWS_TOOL_ENV};

#[test]
fn kept_names_returns_path_windows_tools_and_requested_names() {
    for (windows, keep, expected) in [
        (false, vec!["CARGO_HOME".to_string()], vec!["PATH", "CARGO_HOME"]),
        (true, vec!["CARGO_HOME".to_string()], vec!["PATH", "SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData", "CARGO_HOME"]),
        (true, Vec::new(), vec!["PATH", "SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"]),
    ] {
        let expected: Vec<std::ffi::OsString> = expected.into_iter().map(Into::into).collect();
        assert_eq!(kept_names(windows, &keep), expected);
    }

    for name in WINDOWS_TOOL_ENV {
        assert!(!cjin_rows::COMPILER_ENV.iter().any(|compiler| compiler.eq_ignore_ascii_case(name)));
    }

    let scratch_home_names = ["USERPROFILE", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP", "HOMEDRIVE", "HOMEPATH"];
    for kept in kept_names(true, &[]) {
        let kept = kept.to_string_lossy();
        assert!(!scratch_home_names.iter().any(|name| kept.eq_ignore_ascii_case(name)));
    }
}
