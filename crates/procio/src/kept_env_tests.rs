// codechi:test zut
use std::ffi::OsString;

use crate::kept_env::kept_env;

fn pairs(list: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    list.iter().map(|(name, value)| (name.into(), value.into())).collect()
}

#[test]
fn kept_env_keeps_only_listed_inherited_variables() {
    let unix = [("PATH", "/bin"), ("SECRET", "s"), ("LANG", "C")];
    let windows = [("Path", r"C:\bin"), ("SECRET", "s")];
    let windows_tools = [
        ("SYSTEMROOT", r"C:\Windows"),
        ("ProgramFiles(x86)", r"C:\Program Files (x86)"),
        ("USERPROFILE", r"C:\Users\bob"),
    ];
    for (name, inherited, keep, fold_case, expected) in [
        ("listed kept in inherited order", &unix[..], vec!["LANG", "PATH"], false, vec![
            ("PATH", "/bin"),
            ("LANG", "C"),
        ]),
        ("unlisted dropped", &unix[..], vec!["PATH"], false, vec![("PATH", "/bin")]),
        ("listed but absent is absent", &unix[..], vec!["PATH", "NOT_SET"], false, vec![("PATH", "/bin")]),
        ("empty list keeps nothing", &unix[..], vec![], false, vec![]),
        ("exact case does not keep Path for PATH", &windows[..], vec!["PATH"], false, vec![]),
        ("folded case keeps Path for PATH, as spelled", &windows[..], vec!["PATH"], true, vec![("Path", r"C:\bin")]),
        ("folded case still drops unlisted", &windows[..], vec!["path", "LANG"], true, vec![("Path", r"C:\bin")]),
        (
            "windows tool names kept as inherited, home dropped",
            &windows_tools[..],
            vec!["PATH", "SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"],
            true,
            vec![("SYSTEMROOT", r"C:\Windows"), ("ProgramFiles(x86)", r"C:\Program Files (x86)")],
        ),
    ] {
        let keep: Vec<OsString> = keep.into_iter().map(OsString::from).collect();
        assert_eq!(kept_env(&keep, pairs(inherited), fold_case), pairs(&expected), "{name}");
    }
}
