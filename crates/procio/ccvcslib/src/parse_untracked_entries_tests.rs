//! Expected paths are written out by hand: on unix a name that is not UTF-8 keeps its own bytes; off unix it is
//! Failed.

use crate::parse_untracked_entries::parse_untracked_entries;
use crate::VcsError;
use std::path::PathBuf;

/// A row: its name, the NUL-separated output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<PathBuf>, VcsError>);

#[test]
fn parse_untracked_entries_splits_on_nul_keeping_order_repeats_and_bytes() {
    let mut rows: Vec<Row> = vec![
        ("empty input", b"", Ok(vec![])),
        (
            "order and repeats kept, empty pieces dropped",
            b"b\0\0a/x\0nested/\0b\0",
            Ok(vec!["b".into(), "a/x".into(), "nested/".into(), "b".into()]),
        ),
        ("a last piece without its NUL", b"a\0caf\xc3\xa9", Ok(vec!["a".into(), "caf\u{e9}".into()])),
    ];
    #[cfg(unix)]
    rows.push((
        "not UTF-8 keeps its bytes",
        b"ok\0odd\xff\0",
        Ok(vec![
            "ok".into(),
            PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"odd\xff")),
        ]),
    ));
    #[cfg(not(unix))]
    rows.push(("not UTF-8 is Failed", b"ok\0odd\xff\0", Err(VcsError::Failed("path is not valid UTF-8".into()))));
    // Compared as bytes: `PathBuf` equality ignores a trailing `/`, which marks a nested repository.
    let bytes = |answer: Result<Vec<PathBuf>, VcsError>| {
        answer.map(|paths| paths.iter().map(|path| path.as_os_str().as_encoded_bytes().to_vec()).collect::<Vec<_>>())
    };
    for (name, input, expected) in rows {
        assert_eq!(bytes(parse_untracked_entries(input)), bytes(expected), "{name}");
    }
}
