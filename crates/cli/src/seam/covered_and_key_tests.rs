use std::path::Path;

use super::covered_and_key::covered_and_key;
use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};
use runners::CoveredCode;

fn text(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, text.as_bytes().to_vec()) }
}

/// The code read before the run: a cargo workspace where `pa` depends on `pb` by path and `pc` stands alone, every
/// entry holding its bytes.
fn before(pa_manifest: &str) -> CoveredCode {
    let entries = vec![
        text("Cargo.lock", "lock"),
        text("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        text("crates/a/Cargo.toml", pa_manifest),
        text("crates/a/src/lib.rs", "a"),
        text("crates/b/Cargo.toml", "[package]\nname = \"pb\"\n"),
        text("crates/b/src/lib.rs", "b"),
        text("crates/c/Cargo.toml", "[package]\nname = \"pc\"\n"),
        text("crates/c/src/lib.rs", "c"),
    ];
    CoveredCode { entries, hash: "feed".into() }
}

/// A row: its name, the check, the manifest of `pa` in the code read before, and the package paths, or a part of the
/// error.
type Row<'a> = (&'a str, Check, &'a str, Result<Option<Vec<&'a str>>, &'a str>);

#[test]
fn covered_and_key_works_out_the_package_paths_from_the_code_read_before() {
    let check = |cover| Check {
        runner: Some("cargo".into()),
        ..Check::new("pa".into(), "jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, cover)
    };
    let package = check(Cover::Package(Some("pa".into())));
    let pa = "[package]\nname = \"pa\"\n[dependencies]\npb = { path = \"../b\" }\n";
    let rows: Vec<Row> = vec![
        ("a package: pa, its path dependency pb and the top files", package.clone(), pa, Ok(Some(vec!["Cargo.lock", "Cargo.toml", "crates/a", "crates/b"]))),
        ("a paths cover has no package paths", check(Cover::Paths(vec!["crates/a".into()])), pa, Ok(None)),
        ("an unreadable manifest breaks the check", package, "[package\n", Err("crates/a/Cargo.toml is not valid TOML")),
    ];
    // No file is read under the top: every manifest the before read holds has its bytes.
    let top = Path::new("/nonexistent/jin-covered-and-key");
    let mut failures = Vec::new();
    for (name, check, manifest, expected) in rows {
        match (covered_and_key(&check, &[], top, Some(Ok(before(manifest)))), expected) {
            (Ok(keyed), Ok(want)) => {
                let got = keyed.package.as_ref().map(|paths| paths.iter().map(String::as_str).collect::<Vec<_>>());
                if got != want || keyed.covered.hash != "feed" || keyed.key.code != "feed" {
                    failures.push(format!("{name}: got {got:?} over {}, expected {want:?}", keyed.covered.hash));
                }
            }
            (Err(why), Err(part)) if why.contains(part) => {}
            (Ok(keyed), Err(part)) => failures.push(format!("{name}: got {:?}, expected an error {part}", keyed.package)),
            (Err(why), expected) => failures.push(format!("{name}: got {why}, expected {expected:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
