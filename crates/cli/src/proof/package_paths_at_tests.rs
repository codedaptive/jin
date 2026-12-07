use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::package_paths_at;

fn check(cover: Cover) -> Check {
    Check {
        runner: Some("cargo".into()),
        ..Check::new("unit".into(), "jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, cover)
    }
}

fn text(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, text.as_bytes().to_vec()) }
}

/// A cargo workspace: `pa` depends on `pb` by path, `pc` stands alone, with a README at the top.
fn workspace(pa_manifest: &str) -> Vec<CoverEntry> {
    vec![
        text("Cargo.lock", "lock"),
        text("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        text("README.md", "readme"),
        text("crates/a/Cargo.toml", pa_manifest),
        text("crates/a/src/lib.rs", "a"),
        text("crates/b/Cargo.toml", "[package]\nname = \"pb\"\n"),
        text("crates/b/src/lib.rs", "b"),
        text("crates/c/Cargo.toml", "[package]\nname = \"pc\"\n"),
        text("crates/c/src/lib.rs", "c"),
    ]
}

/// A row: its name, the check, the manifest of `pa`, and the paths it resolves to, or a part of the error.
type Row<'a> = (&'a str, Check, &'a str, Result<Option<Vec<&'a str>>, &'a str>);

#[test]
fn package_paths_at_resolves_a_package_cover_and_no_other() {
    let pa = "[package]\nname = \"pa\"\n[dependencies]\npb = { path = \"../b\" }\n";
    let package = check(Cover::Package(Some("pa".into())));
    let rows: Vec<Row> = vec![
        (
            "a package: its folder, its path dependency's and the top files",
            package.clone(),
            pa,
            Ok(Some(vec!["Cargo.lock", "Cargo.toml", "crates/a", "crates/b"])),
        ),
        ("a repository cover", check(Cover::Repository), pa, Ok(None)),
        ("a paths cover", check(Cover::Paths(vec!["crates/a".into()])), pa, Ok(None)),
        ("a manifest that is not TOML", package, "[package\n", Err("crates/a/Cargo.toml is not valid TOML")),
    ];
    let mut failures = Vec::new();
    for (name, check, manifest, expected) in rows {
        let entries = workspace(manifest);
        let got = package_paths_at(&runners::EntriesReader::new(&entries), &check);
        let matches = match (&got, &expected) {
            (Ok(got), Ok(want)) => {
                got.as_ref().map(|paths| paths.iter().map(String::as_str).collect::<Vec<_>>()) == *want
            }
            (Err(why), Err(part)) => why.contains(part),
            _ => false,
        };
        if !matches {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
