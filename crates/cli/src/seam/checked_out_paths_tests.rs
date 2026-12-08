use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};
use std::path::PathBuf;

use super::checked_out_paths::checked_out_paths;

#[test]
fn checked_out_paths_selects_paths_in_order() {
    let entry = |path: &str, state| TrackedEntry { path: path.into(), kind: RevisionEntryKind::File, state };
    let rows = [
        (vec![], vec![]),
        (vec![entry("left", WorkTreeState::LeftOut), entry("missing", WorkTreeState::Missing)], vec![]),
        (vec![entry("z", WorkTreeState::CheckedOut), entry("left", WorkTreeState::LeftOut), entry("a", WorkTreeState::CheckedOut)], vec![PathBuf::from("z"), PathBuf::from("a")]),
    ];
    for (entries, expected) in rows {
        assert_eq!(checked_out_paths(&entries), expected);
    }
}
