use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::way_finding::way_finding;
use crate::cover::EntriesReader;

/// A case's name, the top Cargo.toml, the check file, and what `way_finding` gives.
type Row = (&'static str, &'static str, &'static str, Result<Vec<String>, String>);

fn workspace(top: &str) -> Vec<CoverEntry> {
    [
        ("Cargo.toml", top),
        ("crates/app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nmid = { path = \"../mid\" }\n"),
        ("crates/app/tests/jin.toml", ""),
        ("crates/beta/Cargo.toml", "[package]\nname = \"beta\"\n"),
        ("crates/leaf/Cargo.toml", "[package]\nname = \"leaf\"\n"),
        ("crates/mid/Cargo.toml", "[package]\nname = \"mid\"\n"),
    ]
    .into_iter()
    .map(|(path, text)| CoverEntry {
        path: path.into(),
        content: EntryContent::File { executable: false, bytes: text.as_bytes().to_vec() },
    })
    .collect()
}

#[test]
fn way_finding_names_unrelated_cargo_members_and_preserves_errors() {
    let members = "[workspace]\nmembers = [\"crates/*\"]\n";
    let rows: Vec<Row> = vec![
        (
            "member and path dependency excluded",
            members,
            "crates/app/tests/jin.toml",
            Ok(vec!["crates/beta/Cargo.toml".into(), "crates/leaf/Cargo.toml".into()]),
        ),
        ("virtual workspace root", members, "jin.toml", Ok(vec![])),
        (
            "outside member error",
            "[workspace]\nmembers = [\"../far\"]\n",
            "crates/app/tests/jin.toml",
            Err("the workspace member `../far` is outside the repository: fix the members list, or write jin.toml by hand".into()),
        ),
    ];
    let mut failures = Vec::new();
    for (name, top, file, want) in rows {
        let mut check = Check::new("example".into(), file.into(), vec!["true".into()], Kind::Test, Cover::Package(None));
        check.runner = Some("cargo".into());
        let entries = workspace(top);
        let got = way_finding(&check, &EntriesReader::new(&entries));
        if got != want {
            failures.push(format!("{name}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
