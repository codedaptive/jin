use super::not_checked_out_paths::not_checked_out_paths;
use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};
use runners::Absence;
use std::path::{Path, PathBuf};

/// A row: its name, the listing, the tracked entries, the paths on disk, and the answer.
type Row = (&'static str, Result<Vec<(String, Absence)>, String>, Vec<TrackedEntry>, Vec<&'static str>, Vec<String>);

/// Every entry is `CheckedOut`, so an answer that drops one shows the state is not read.
fn entry(path: PathBuf) -> TrackedEntry {
    TrackedEntry { path, kind: RevisionEntryKind::File, state: WorkTreeState::CheckedOut }
}

#[test]
fn not_checked_out_paths_keeps_the_listing_or_the_entries_missing_from_disk() {
    let rows: [Row; 3] = [
        ("empty listing gives none", Ok(vec![]), vec![entry("gone.rs".into())], vec![], vec![]),
        (
            "mixed left out and deleted keeps both in order; entries are not read",
            Ok(vec![
                ("b/x.rs".into(), Absence::LeftOut),
                ("a/gone.rs".into(), Absence::Deleted),
                ("a/y.rs".into(), Absence::LeftOut),
            ]),
            vec![entry("c/missing.rs".into())],
            vec![],
            vec!["b/x.rs".into(), "a/gone.rs".into(), "a/y.rs".into()],
        ),
        (
            "listing error gives the entries missing from disk in entries' order",
            Err("jj: no such workspace".into()),
            vec![entry("z/gone.rs".into()), entry("jin.toml".into()), entry("a/gone.rs".into()), entry("a/here.rs".into())],
            vec!["jin.toml", "a/here.rs"],
            vec!["z/gone.rs".into(), "a/gone.rs".into()],
        ),
    ];
    for (name, absent, entries, present, want) in rows {
        let on_disk = |path: &Path| present.iter().any(|p| path == Path::new(p));
        assert_eq!(not_checked_out_paths(absent, &entries, &on_disk), want, "{name}");
    }

    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let entries = [entry(PathBuf::from(OsStr::from_bytes(b"bad\xff.rs"))), entry("gone.rs".into())];
        let answer = not_checked_out_paths(Err("jj: no such workspace".into()), &entries, &|_| false);
        assert_eq!(answer, vec!["gone.rs".to_string()], "listing error drops a missing entry whose path is not UTF-8");
    }
}
