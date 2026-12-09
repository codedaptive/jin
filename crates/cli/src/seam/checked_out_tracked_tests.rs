use super::checked_out_tracked::checked_out_tracked;
use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};
use runners::Absence;

/// A row: its name, the listing, the tracked entries, and the answer.
type Row = (&'static str, Result<Vec<(String, Absence)>, String>, Vec<TrackedEntry>, Vec<&'static str>);

#[test]
fn checked_out_tracked_drops_the_listed_paths_or_falls_back() {
    let entry = |path: &str, state| TrackedEntry { path: path.into(), kind: RevisionEntryKind::File, state };
    let rows: [Row; 2] = [
        (
            "listing drops a left-out and a deleted path and keeps an unnamed skip-worktree entry",
            Ok(vec![("b/left.rs".into(), Absence::LeftOut), ("gone.rs".into(), Absence::Deleted)]),
            vec![
                entry("z.rs", WorkTreeState::CheckedOut),
                entry("b/left.rs", WorkTreeState::LeftOut),
                entry("skip.rs", WorkTreeState::LeftOut),
                entry("gone.rs", WorkTreeState::Missing),
                entry("a.rs", WorkTreeState::CheckedOut),
            ],
            vec!["z.rs", "skip.rs", "a.rs"],
        ),
        (
            "listing error falls back to the checked-out entries",
            Err("git ls-files failed".into()),
            vec![entry("z.rs", WorkTreeState::CheckedOut), entry("skip.rs", WorkTreeState::LeftOut), entry("a.rs", WorkTreeState::CheckedOut)],
            vec!["z.rs", "a.rs"],
        ),
    ];
    for (name, absent, entries, want) in rows {
        assert_eq!(checked_out_tracked(&entries, &absent), want, "{name}");
    }
}
