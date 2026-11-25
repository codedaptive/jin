use std::ffi::OsStr;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use crate::path_candidates::path_candidates;

#[test]
fn path_candidates_cases() {
    let dirs = std::env::join_paths(["a", "b"]).unwrap();
    let empty_entry = std::env::join_paths(["", "a"]).unwrap();
    let sub_tool = format!("sub{MAIN_SEPARATOR}tool");
    type Case<'a> = (&'a str, &'a str, Option<&'a OsStr>, Option<&'a str>, &'a [&'a str]);
    let cases: &[Case<'_>] = &[
        ("empty program", "", Some(&dirs), None, &[]),
        ("missing PATH", "tool", None, None, &[]),
        ("empty PATH entry", "tool", Some(&empty_entry), None, &["a/tool"]),
        ("no PATHEXT", "tool", Some(&dirs), None, &["a/tool", "b/tool"]),
        ("extensions in directory order", "npm", Some(&dirs), Some(".COM;.EXE;.BAT;.CMD"),
            &["a/npm.COM", "a/npm.EXE", "a/npm.BAT", "a/npm.CMD",
              "b/npm.COM", "b/npm.EXE", "b/npm.BAT", "b/npm.CMD"]),
        ("existing extension ignores case", "npm.cmd", Some(&dirs), Some(".COM;.CMD"),
            &["a/npm.cmd", "b/npm.cmd"]),
        ("unrecognized extension", "tool.sh", Some(&dirs), Some(".COM;.EXE"),
            &["a/tool.sh.COM", "a/tool.sh.EXE", "b/tool.sh.COM", "b/tool.sh.EXE"]),
        ("empty PATHEXT entry", "npm", Some(&dirs), Some(".EXE;;.CMD"),
            &["a/npm.EXE", "a/npm.CMD", "b/npm.EXE", "b/npm.CMD"]),
        ("path ignores PATH", &sub_tool, Some(&dirs), None, &["sub/tool"]),
        ("path with extensions", &sub_tool, Some(&dirs), Some(".EXE;.CMD"),
            &["sub/tool.EXE", "sub/tool.CMD"]),
    ];
    for (label, program, path, pathext, expected) in cases {
        let actual = path_candidates(OsStr::new(program), *path, pathext.map(OsStr::new));
        let expected: Vec<PathBuf> = expected.iter().map(Path::new).map(Path::to_path_buf).collect();
        assert_eq!(actual, expected, "{label}");
    }
}
