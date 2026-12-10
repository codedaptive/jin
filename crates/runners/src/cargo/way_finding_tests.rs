use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::way_finding::way_finding;
use crate::cover::EntriesReader;

/// A case's name, the top Cargo.toml, the check file, the check's run command, and what `way_finding` gives.
type Row = (&'static str, &'static str, &'static str, &'static [&'static str], Result<Vec<String>, String>);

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
        content: EntryContent::file(false, text.as_bytes().to_vec()),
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
            &["true"],
            Ok(vec!["crates/beta/Cargo.toml".into(), "crates/leaf/Cargo.toml".into()]),
        ),
        ("virtual workspace root", members, "jin.toml", &["true"], Ok(vec![])),
        (
            "outside member error",
            "[workspace]\nmembers = [\"../far\"]\n",
            "crates/app/tests/jin.toml",
            &["true"],
            Err(concat!(
                "the workspace member `../far` is outside the repository: ",
                "fix the members list, or write jin.toml by hand",
            )
            .into()),
        ),
        (
            "no members: a -p cargo cannot select",
            "[package]\nname = \"top\"\n[workspace]\n",
            "jin.toml",
            &["cargo", "test", "-p", "beta"],
            Err(concat!(
                "check `example`: -p beta names crates/beta/Cargo.toml, which cargo cannot select: ",
                "it is not the loaded package, a member of its workspace or a path dependency of one: ",
                "fix the command",
            )
            .into()),
        ),
        (
            "--exclude without --workspace",
            members,
            "crates/app/tests/jin.toml",
            &["cargo", "test", "--exclude", "beta"],
            Err("check `example`: --exclude can only be used together with --workspace: fix the command".into()),
        ),
    ];
    let mut failures = Vec::new();
    for (name, top, file, run, want) in rows {
        let mut check = Check::new(
            "example".into(),
            file.into(),
            run.iter().map(|arg| arg.to_string()).collect(),
            Kind::Test,
            Cover::Package(None),
        );
        check.runner = Some("cargo".into());
        let entries = workspace(top);
        let got = way_finding(&check, &EntriesReader::new(&entries));
        if got != want {
            failures.push(format!("{name}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
