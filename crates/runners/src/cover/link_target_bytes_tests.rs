use std::path::PathBuf;

use super::link_target_bytes::link_target_bytes;

/// A row: its name, the link's target and the bytes wanted.
type Row = (&'static str, PathBuf, Option<Vec<u8>>);

#[test]
fn link_target_bytes_gives_the_bytes_the_commit_tree_holds() {
    #[cfg(unix)]
    let rows: Vec<Row> = {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        vec![
            ("relative path kept", PathBuf::from("../a/b"), Some(b"../a/b".to_vec())),
            ("not UTF-8 kept byte for byte", PathBuf::from(OsStr::from_bytes(b"a\xffb")), Some(b"a\xffb".to_vec())),
            ("a backslash kept as is", PathBuf::from("a\\b"), Some(b"a\\b".to_vec())),
        ]
    };
    #[cfg(not(unix))]
    let rows: Vec<Row> = {
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut rows: Vec<Row> = vec![
            ("backslashes turned to slashes", PathBuf::from("..\\a\\b"), Some(b"../a/b".to_vec())),
            ("slashes kept", PathBuf::from("../a/b"), Some(b"../a/b".to_vec())),
        ];
        // An unpaired surrogate: a Windows path that is not UTF-8, so it is refused.
        #[cfg(windows)]
        {
            use std::ffi::OsString;
            use std::os::windows::ffi::OsStringExt;
            rows.push(("not UTF-8 refused", PathBuf::from(OsString::from_wide(&[0xD800])), None));
        }
        rows
    };
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, target, want)| {
            let got = link_target_bytes(&target);
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
