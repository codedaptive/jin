use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};

use super::not_checked_out_paths::not_checked_out_paths;

#[test]
fn not_checked_out_paths_selects_text_paths_in_order() {
    let entry = |path: &str, state| TrackedEntry { path: path.into(), kind: RevisionEntryKind::File, state };
    let rows = [
        (vec![], vec![]),
        (vec![entry("in/a.rs", WorkTreeState::CheckedOut)], vec![]),
        (vec![entry("out/a.rs", WorkTreeState::LeftOut), entry("in/a.rs", WorkTreeState::CheckedOut), entry("d.rs", WorkTreeState::Missing)], vec!["out/a.rs", "d.rs"]),
    ];
    for (entries, expected) in rows {
        assert_eq!(not_checked_out_paths(&entries), expected);
    }
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let entries = [TrackedEntry { path: OsStr::from_bytes(b"bad\xff").into(), kind: RevisionEntryKind::File, state: WorkTreeState::Missing }, entry("ok", WorkTreeState::LeftOut)];
        assert_eq!(not_checked_out_paths(&entries), ["ok"]);
    }
}
