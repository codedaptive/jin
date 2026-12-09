use super::not_checked_out_paths::not_checked_out_paths;
use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};
use runners::Absence;
use std::path::{Path, PathBuf};

/// A row: its name, the listing, the tracked entries, and the answer. Every row's listing is `Ok`, so the answer is
/// the listing. The `Err` listing's answer, read from the disk, is proved by not_checked_out_paths_disk_tests.rs, and
/// `runners::missing_from_disk` itself by runners' tests/run_check/missing_from_disk.rs.
type Row = (&'static str, Result<Vec<(String, Absence)>, String>, Vec<TrackedEntry>, Vec<String>);

/// Every entry is `CheckedOut` and none is on disk under the root the rows pass, so an answer that holds one shows
/// the entries were read.
fn entry(path: PathBuf) -> TrackedEntry {
    TrackedEntry { path, kind: RevisionEntryKind::File, state: WorkTreeState::CheckedOut }
}

#[test]
fn not_checked_out_paths_keeps_the_listing() {
    let rows: [Row; 2] = [
        ("empty listing gives none", Ok(vec![]), vec![entry("gone.rs".into())], vec![]),
        (
            "mixed left out and deleted keeps both in order; entries are not read",
            Ok(vec![
                ("b/x.rs".into(), Absence::LeftOut),
                ("a/gone.rs".into(), Absence::Deleted),
                ("a/y.rs".into(), Absence::LeftOut),
            ]),
            vec![entry("c/missing.rs".into())],
            vec!["b/x.rs".into(), "a/gone.rs".into(), "a/y.rs".into()],
        ),
    ];
    for (name, absent, entries, want) in rows {
        assert_eq!(not_checked_out_paths(absent, &entries, Path::new("/nonexistent-root")), want, "{name}");
    }
}
