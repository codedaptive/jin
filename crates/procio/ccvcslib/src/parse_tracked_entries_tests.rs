use crate::parse_tracked_entries::parse_tracked_entries;
use crate::WorkTreeState::{self, CheckedOut, LeftOut, Missing};
use crate::{TrackedEntry, VcsError};
use std::path::PathBuf;

/// A row: its name, the ls-files output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<TrackedEntry>, VcsError>);

fn entry(path: &str, state: WorkTreeState) -> TrackedEntry {
    TrackedEntry { path: PathBuf::from(path), state }
}

#[test]
fn parse_tracked_entries_reads_ls_files_tagged_output() {
    let unreadable = Err(VcsError::Failed("ls-files gave an entry that cannot be read".to_string()));
    let rows: Vec<Row> = vec![
        ("empty input", b"", Ok(vec![])),
        ("cached entries keep order", b"H b\0H a/c\0", Ok(vec![entry("b", CheckedOut), entry("a/c", CheckedOut)])),
        ("skip-worktree is left out", b"H a\0S out/b\0", Ok(vec![entry("a", CheckedOut), entry("out/b", LeftOut)])),
        (
            "cached then deleted is one missing entry",
            b"H gone\0H keep\0R gone\0",
            Ok(vec![entry("gone", Missing), entry("keep", CheckedOut)]),
        ),
        ("unmerged stages are one entry", b"M x\0M x\0M x\0", Ok(vec![entry("x", CheckedOut)])),
        ("unmerged then deleted is missing", b"M x\0M x\0R x\0", Ok(vec![entry("x", Missing)])),
        ("left out beats missing", b"R x\0S x\0", Ok(vec![entry("x", LeftOut)])),
        ("last entry without NUL", b"H a\0H b", Ok(vec![entry("a", CheckedOut), entry("b", CheckedOut)])),
        ("unknown tag", b"H a\0K x\0", unreadable.clone()),
        ("no space after tag", b"Hx\0", unreadable.clone()),
        ("tag and space without a path", b"H \0", unreadable),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_tracked_entries(input), expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn parse_tracked_entries_keeps_a_non_utf8_path_on_unix() {
    use std::os::unix::ffi::OsStrExt;
    let entries = parse_tracked_entries(b"H caf\xe9\0").expect("any bytes are a unix path");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path.as_os_str().as_bytes(), b"caf\xe9");
    assert_eq!(entries[0].state, CheckedOut);
}
