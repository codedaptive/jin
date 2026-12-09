use std::collections::BTreeSet;
use std::path::PathBuf;

use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::folder_read::FolderRead;
use super::way_finding_in::way_finding_in;

#[test]
fn way_finding_in_uses_the_registered_runner() {
    let entries = [
        ("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        ("crates/app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nmid = { path = \"../mid\" }\n"),
        ("crates/app/tests/jin.toml", ""),
        ("crates/beta/Cargo.toml", "[package]\nname = \"beta\"\n"),
        ("crates/leaf/Cargo.toml", "[package]\nname = \"leaf\"\n"),
        ("crates/mid/Cargo.toml", "[package]\nname = \"mid\"\n"),
    ]
    .into_iter()
    .map(|(path, text)| CoverEntry {
        path: path.into(),
        content: EntryContent::file(false, text.as_bytes().to_vec()),
    })
    .collect();
    let folder = FolderRead { entries, tracked: BTreeSet::new(), root: PathBuf::new(), left_out: BTreeSet::new() };
    let rows: [(Option<&str>, Kind, BTreeSet<String>); 8] = [
        (Some("cargo"), Kind::Test, BTreeSet::from(["crates/beta/Cargo.toml".into(), "crates/leaf/Cargo.toml".into()])),
        (Some("junit"), Kind::Test, BTreeSet::new()),
        (Some("swift"), Kind::Test, BTreeSet::new()),
        (Some("pytest"), Kind::Test, BTreeSet::new()),
        (Some("go"), Kind::Test, BTreeSet::new()),
        (Some("vitest"), Kind::Test, BTreeSet::new()),
        (Some("tap"), Kind::Test, BTreeSet::new()),
        (None, Kind::Command, BTreeSet::new()),
    ];
    let mut failures = Vec::new();
    for (runner, kind, want) in rows {
        let mut check = Check::new(
            "example".into(), "crates/app/tests/jin.toml".into(), vec!["true".into()], kind, Cover::Package(None),
        );
        check.runner = runner.map(str::to_owned);
        let got = way_finding_in(&folder, &check);
        if got.as_ref() != Ok(&want) {
            failures.push(format!("{runner:?}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
