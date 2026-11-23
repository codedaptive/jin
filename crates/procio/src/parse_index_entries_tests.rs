use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use crate::index_entry::IndexEntry;
use crate::parse_index_entries::parse_index_entries;
use crate::work_tree_state::WorkTreeState::{self, CheckedOut, Missing, SkipWorktree};

/// A row: its name, the ls-files output, the expected parse.
type Row = (&'static str, &'static [u8], Option<Vec<IndexEntry>>);

fn entry(path: &[u8], state: WorkTreeState) -> IndexEntry {
    IndexEntry { path: PathBuf::from(OsString::from_vec(path.to_vec())), state }
}

#[test]
fn parse_index_entries_reads_ls_files_tagged_output() {
    let rows: Vec<Row> = vec![
        ("empty input", b"", Some(vec![])),
        ("cached entries keep order", b"H b\0H a/c\0", Some(vec![entry(b"b", CheckedOut), entry(b"a/c", CheckedOut)])),
        (
            "skip-worktree is skip-worktree",
            b"H a\0S out/b\0",
            Some(vec![entry(b"a", CheckedOut), entry(b"out/b", SkipWorktree)]),
        ),
        (
            "cached then deleted is one missing entry",
            b"H gone\0H keep\0R gone\0",
            Some(vec![entry(b"gone", Missing), entry(b"keep", CheckedOut)]),
        ),
        ("unmerged stages are one entry", b"M x\0M x\0M x\0", Some(vec![entry(b"x", CheckedOut)])),
        ("unmerged then deleted is missing", b"M x\0M x\0R x\0", Some(vec![entry(b"x", Missing)])),
        ("last entry without NUL", b"H a\0H b", Some(vec![entry(b"a", CheckedOut), entry(b"b", CheckedOut)])),
        ("non-UTF-8 path kept", b"H caf\xe9\0", Some(vec![entry(b"caf\xe9", CheckedOut)])),
        ("unknown tag", b"H a\0K x\0", None),
        ("no space after tag", b"Hx\0", None),
    ];
    for (name, input, expected) in rows {
        assert_eq!(parse_index_entries(input), expected, "{name}");
    }
}
