use crate::parse_tracked_entries::parse_tracked_entries;
use crate::RevisionEntryKind::{self, ExecutableFile, File, Link, NestedRepository};
use crate::WorkTreeState::{self, CheckedOut, LeftOut, Missing};
use crate::{TrackedEntry, VcsError};
use std::path::PathBuf;

/// A row: its name, the ls-files output, the expected parse.
type Row = (&'static str, &'static [u8], Result<Vec<TrackedEntry>, VcsError>);

fn entry(path: &str, kind: RevisionEntryKind, state: WorkTreeState) -> TrackedEntry {
    TrackedEntry { path: PathBuf::from(path), kind, state }
}

#[test]
fn parse_tracked_entries_reads_ls_files_staged_tagged_output() {
    let unreadable = Err(VcsError::Failed("ls-files gave an entry that cannot be read".into()));
    let rows: Vec<Row> = vec![
        ("empty input", b"", Ok(vec![])),
        (
            "cached entries keep order",
            b"H 100644 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391 0\tb\0H 100644 8baef1b4abc478178b004d62031cf7fe6db6f903 0\ta/c\0",
            Ok(vec![entry("b", File, CheckedOut), entry("a/c", File, CheckedOut)]),
        ),
        (
            "skip-worktree is left out",
            b"H 100644 e69de29 0\ta\0S 100644 e69de29 0\tout/b\0",
            Ok(vec![entry("a", File, CheckedOut), entry("out/b", File, LeftOut)]),
        ),
        (
            "cached then deleted is one missing entry",
            b"H 100644 e69de29 0\tgone\0H 100644 e69de29 0\tkeep\0R 100644 e69de29 0\tgone\0",
            Ok(vec![entry("gone", File, Missing), entry("keep", File, CheckedOut)]),
        ),
        (
            "unmerged stages are one entry with the first stage's kind",
            b"M 100755 aaaaaaa 1\tx\0M 100644 bbbbbbb 2\tx\0M 120000 ccccccc 3\tx\0",
            Ok(vec![entry("x", ExecutableFile, CheckedOut)]),
        ),
        (
            "unmerged then deleted is missing",
            b"M 100644 aaaaaaa 1\tx\0M 100644 bbbbbbb 2\tx\0R 100644 bbbbbbb 2\tx\0",
            Ok(vec![entry("x", File, Missing)]),
        ),
        ("left out beats missing", b"R 100644 e69de29 0\tx\0S 100644 e69de29 0\tx\0", Ok(vec![entry("x", File, LeftOut)])),
        (
            "last entry without NUL",
            b"H 100644 e69de29 0\ta\0H 100644 e69de29 0\tb",
            Ok(vec![entry("a", File, CheckedOut), entry("b", File, CheckedOut)]),
        ),
        ("mode 100644 is a file", b"H 100644 e69de29 0\tf\0", Ok(vec![entry("f", File, CheckedOut)])),
        ("mode 100755 is an executable file", b"H 100755 e69de29 0\tf\0", Ok(vec![entry("f", ExecutableFile, CheckedOut)])),
        ("mode 120000 is a link", b"H 120000 e69de29 0\tf\0", Ok(vec![entry("f", Link, CheckedOut)])),
        ("mode 160000 is a nested repository", b"H 160000 e69de29 0\tf\0", Ok(vec![entry("f", NestedRepository, CheckedOut)])),
        ("a path with a space and a tab", b"H 100644 e69de29 0\tmy notes\tx\0", Ok(vec![entry("my notes\tx", File, CheckedOut)])),
        ("mode 040000 fails", b"H 100644 e69de29 0\ta\0H 040000 e69de29 0\td\0", unreadable.clone()),
        ("mode 100664 fails", b"H 100664 e69de29 0\ta\0", unreadable.clone()),
        ("unknown tag", b"H 100644 e69de29 0\ta\0K 100644 e69de29 0\tx\0", unreadable.clone()),
        ("no space after tag", b"H100644 e69de29 0\tx\0", unreadable.clone()),
        ("missing TAB", b"H 100644 e69de29 0 x\0", unreadable.clone()),
        ("header of two fields", b"H 100644 e69de29\tx\0", unreadable.clone()),
        ("header of four fields", b"H 100644 e69de29 0 1\tx\0", unreadable.clone()),
        ("header with an empty field", b"H 100644  0\tx\0", unreadable.clone()),
        ("tag and header without a path", b"H 100644 e69de29 0\t\0", unreadable),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_tracked_entries(input), expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn parse_tracked_entries_keeps_a_non_utf8_path_on_unix() {
    use std::os::unix::ffi::OsStrExt;
    let entries = parse_tracked_entries(b"H 100644 e69de29 0\tcaf\xe9\0").expect("any bytes are a unix path");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path.as_os_str().as_bytes(), b"caf\xe9");
    assert_eq!(entries[0].kind, File);
    assert_eq!(entries[0].state, CheckedOut);
}
