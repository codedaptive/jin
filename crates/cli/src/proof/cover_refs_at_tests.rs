use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::cover_refs_at;

fn check(cover: Cover) -> Check {
    Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover)
}

fn text(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, text.as_bytes().to_vec()) }
}

/// A cargo workspace (`app` depends on `core` by path, `other` stands alone) with a README, ccjin's lock and a results
/// file.
fn workspace() -> Vec<CoverEntry> {
    vec![
        text("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        text("Cargo.lock", "lock"),
        text("README.md", "readme"),
        text("crates/app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\ncore = { path = \"../core\" }\n"),
        text("crates/app/src/lib.rs", "app"),
        text("crates/core/Cargo.toml", "[package]\nname = \"core\"\n"),
        text("crates/core/src/lib.rs", "core"),
        text("crates/other/Cargo.toml", "[package]\nname = \"other\"\n"),
        text(".jin/lock", "lock"),
        text("out/results.xml", "results"),
    ]
}

/// A row: its name, the check, the entries, and the indexes into them of what it covers, in order, or a part of the
/// error.
type Row<'a> = (&'a str, Check, &'a [CoverEntry], Result<&'a [usize], &'a str>);

#[test]
fn cover_refs_at_borrows_the_covered_entries_reading_a_package_through_the_reader() {
    let entries = workspace();
    // The same workspace with `crates/core/Cargo.toml` an entry holding only its git id (not the empty blob's): a
    // reader with no top reads nothing from disk, so resolving `app` cannot read that manifest.
    let id_only: Vec<CoverEntry> = workspace()
        .into_iter()
        .map(|entry| match entry.path.as_str() {
            "crates/core/Cargo.toml" => CoverEntry {
                path: entry.path,
                content: EntryContent::File {
                    executable: false,
                    bytes: Vec::new(),
                    id: Some("0123456789abcdef0123456789abcdef01234567".into()),
                },
            },
            _ => entry,
        })
        .collect();
    let app = Check { runner: Some("cargo".into()), ..check(Cover::Package(Some("app".into()))) };
    let rows: Vec<Row> = vec![
        ("a paths cover", check(Cover::Paths(vec!["crates/app".into()])), &entries, Ok(&[3, 4])),
        ("the whole repository, never-covered left out", check(Cover::Repository), &entries, Ok(&[0, 1, 2, 3, 4, 5, 6, 7, 9])),
        (
            "the results file left out",
            Check { results: Some("out/results.xml".into()), ..check(Cover::Repository) },
            &entries,
            Ok(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ),
        ("a package resolved through the reader: its path dependency and the top files", app.clone(), &entries, Ok(&[0, 1, 3, 4, 5, 6])),
        (
            "a package under another runner",
            Check { runner: Some("junit".into()), ..app.clone() },
            &entries,
            Err("only the cargo runner can read"),
        ),
        ("a manifest holding only its id, no top", app, &id_only, Err("holds only its git id")),
    ];
    let mut failures = Vec::new();
    for (name, check, entries, expected) in rows {
        match (cover_refs_at(&runners::EntriesReader::new(entries), &check, entries), expected) {
            (Ok(got), Ok(indexes)) => {
                let same = got.len() == indexes.len()
                    && got.iter().zip(indexes).all(|(entry, index)| std::ptr::eq(*entry, &entries[*index]));
                if !same {
                    let paths: Vec<&str> = got.iter().map(|entry| entry.path.as_str()).collect();
                    failures.push(format!("{name}: got {paths:?}, expected entries {indexes:?}"));
                }
            }
            (Err(why), Err(part)) if why.contains(part) => {}
            (got, expected) => failures.push(format!("{name}: got {got:?}, expected {expected:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
