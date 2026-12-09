use super::not_checked_out_paths::not_checked_out_paths;
use crate::integration::scratch_repo::Scratch;
use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};

/// A row: its name, the files the root holds, the tracked entries, and the answer.
type Row = (&'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);

fn entry(path: &str) -> TrackedEntry {
    TrackedEntry { path: path.into(), kind: RevisionEntryKind::File, state: WorkTreeState::CheckedOut }
}

#[test]
fn not_checked_out_paths_reads_the_disk_when_the_listing_fails() {
    let rows: [Row; 2] = [
        (
            "the entries the root does not hold, in entries' order",
            &["a/kept.rs", "c/kept.rs"],
            &["b/gone.rs", "a/kept.rs", "a/gone.rs", "c/kept.rs"],
            &["b/gone.rs", "a/gone.rs"],
        ),
        ("every entry on disk gives none", &["x.rs", "y/z.rs"], &["x.rs", "y/z.rs"], &[]),
    ];
    for (name, on_disk, entries, want) in rows {
        let root = Scratch::new();
        for path in on_disk {
            root.write(path, "text\n");
        }
        let entries: Vec<TrackedEntry> = entries.iter().map(|path| entry(path)).collect();
        assert_eq!(not_checked_out_paths(Err("listing failed".into()), &entries, &root.0), want, "{name}");
    }
}
