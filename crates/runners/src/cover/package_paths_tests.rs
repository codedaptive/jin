use checks::Cover;
use receipts::{CoverEntry, EntryContent};

use super::cover_check::cover_check;
use super::entries_reader::EntriesReader;
use super::package_paths::package_paths;

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

/// A row: its name, the check's cover, and the paths or error expected.
type Row = (&'static str, Cover, Result<Vec<String>, String>);

#[test]
fn package_paths_resolves_only_a_package_cover() {
    let entries = [
        file("README.md", b"r"),
        file("app/Cargo.toml", b"[package]\nname = \"app\"\n"),
        file("app/src/lib.rs", b"a"),
        file("other/Cargo.toml", b"[package]\nname = \"other\"\n"),
    ];
    let rows: [Row; 3] = [
        ("repository", Cover::Repository, Ok(vec![])),
        ("paths", Cover::Paths(vec!["src".into()]), Ok(vec![])),
        ("a named package", Cover::Package(Some("app".into())), Ok(vec!["app".into()])),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, cover, expected)| {
            let got = package_paths(&EntriesReader::new(&entries), &cover_check(cover, Some("cargo")));
            (got != expected).then(|| format!("{name}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
