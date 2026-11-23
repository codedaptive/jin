use crate::cargo_package::CargoPackage;
use crate::cargo_packages::cargo_packages;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// One package as (name, folder, lib, bins, integration).
type Package = (&'static str, &'static str, bool, bool, bool);

/// What `cargo_packages` gives for a repository.
#[derive(Debug)]
enum Want {
    Packages(Option<Vec<Package>>),
    /// An unresolved error: the message's start and end.
    Unresolved(&'static str, &'static str),
}

/// A row's name, the repository's entries, and what `cargo_packages` gives.
type Row = (&'static str, Vec<(String, EntryKind, Vec<u8>)>, Want);

#[test]
fn cargo_packages_reads_the_top_manifest_and_its_members_sorted_by_name() {
    let rows: Vec<Row> = vec![
        ("no Cargo.toml", vec![file("pyproject.toml", b"[project]\n")], Want::Packages(None)),
        (
            "one package at the top",
            vec![file("Cargo.toml", b"[package]\nname = \"solo\"\n"), file("src/main.rs", b"")],
            Want::Packages(Some(vec![("solo", ".", false, true, false)])),
        ),
        (
            "virtual workspace with a glob and an exclude, sorted by name not folder",
            vec![
                file("Cargo.toml", b"[workspace]\nmembers = [\"crates/*\", 3]\nexclude = [\"crates/c-skip\", true]\n"),
                file("crates/a-first/Cargo.toml", b"[package]\nname = \"zeta\"\n"),
                file("crates/a-first/src/lib.rs", b""),
                file("crates/b-second/Cargo.toml", b"[package]\nname = \"alpha\"\n"),
                file("crates/b-second/src/lib.rs", b""),
                file("crates/b-second/tests/a.rs", b""),
                file("crates/c-skip/Cargo.toml", b"[package\n"),
                file("crates/notes/README.md", b""),
            ],
            Want::Packages(Some(vec![
                ("alpha", "crates/b-second", true, false, true),
                ("zeta", "crates/a-first", true, false, false),
            ])),
        ),
        (
            "top package plus a member",
            vec![
                file("Cargo.toml", b"[package]\nname = \"top\"\n\n[workspace]\nmembers = [\"tools/gen\"]\n"),
                file("src/lib.rs", b""),
                file("tools/gen/Cargo.toml", b"[package]\nname = \"gen\"\n"),
                file("tools/gen/src/main.rs", b""),
            ],
            Want::Packages(Some(vec![("gen", "tools/gen", false, true, false), ("top", ".", true, false, false)])),
        ),
        (
            "a broken Cargo.toml outside the members is not read",
            vec![
                file("Cargo.toml", b"[workspace]\nmembers = [\"crates/one\"]\n"),
                file("crates/one/Cargo.toml", b"[package]\nname = \"one\"\n"),
                file("crates/one/src/lib.rs", b""),
                file("fixtures/broken/Cargo.toml", b"[package\n"),
            ],
            Want::Packages(Some(vec![("one", "crates/one", true, false, false)])),
        ),
        (
            "top Cargo.toml not TOML",
            vec![file("Cargo.toml", b"[workspace\n")],
            Want::Unresolved(
                "Cargo.toml is not valid TOML (",
                "), so the check file proposal cannot read it: fix it, or write tensile.toml by hand",
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, want) in rows {
        let got = cargo_packages(&TestReader { entries, refused: vec![] });
        let matches = match (&got, &want) {
            (Ok(found), Want::Packages(expected)) => {
                let expected = expected.as_ref().map(|packages| {
                    packages
                        .iter()
                        .map(|&(name, folder, lib, bins, integration)| CargoPackage {
                            name: name.to_owned(),
                            folder: folder.to_owned(),
                            lib,
                            bins,
                            integration,
                        })
                        .collect::<Vec<_>>()
                });
                *found == expected
            }
            (Err(e), Want::Unresolved(start, end)) => {
                !e.is_read_failure() && e.to_string().starts_with(start) && e.to_string().ends_with(end)
            }
            _ => false,
        };
        if !matches {
            failures.push(format!("{name}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
