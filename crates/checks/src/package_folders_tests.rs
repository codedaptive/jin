use crate::package_folders::package_folders;
use crate::test_reader::TestReader;
use crate::{Check, Cover, EntryKind, Kind};

type Entry = (String, EntryKind, Vec<u8>);

fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

/// A workspace where app depends on mid by path, mid's manifest is `mid_manifest`, and leaf is not depended on.
fn workspace(mid_manifest: &str) -> Vec<Entry> {
    vec![
        file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        file("crates/app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nmid = { path = \"../mid\" }\n"),
        file("crates/app/tests/jin.toml", ""),
        file("crates/leaf/Cargo.toml", "[package]\nname = \"leaf\"\n"),
        file("crates/mid/Cargo.toml", mid_manifest),
    ]
}

/// A case's name, the entries, the check's cover, and the expected folders or error message.
type Row = (&'static str, Vec<Entry>, Cover, Result<Vec<&'static str>, &'static str>);

#[test]
fn package_folders_takes_the_package_and_its_path_dependencies() {
    let mid = "[package]\nname = \"mid\"\n";
    let mid_back_to_app = "[package]\nname = \"mid\"\n[dependencies]\napp = { path = \"../app\" }\n";
    let rows: [Row; 4] = [
        ("package and its path dependency, not leaf", workspace(mid), Cover::Package(None), Ok(vec!["crates/app", "crates/mid"])),
        ("a path-dependency cycle ends", workspace(mid_back_to_app), Cover::Package(None), Ok(vec!["crates/app", "crates/mid"])),
        (
            "a path cover finds the nearest package to the check file",
            workspace(mid),
            Cover::Paths(vec!["crates/app".into()]),
            Ok(vec!["crates/app", "crates/mid"]),
        ),
        (
            "no package above the check file",
            vec![file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"), file("crates/app/tests/jin.toml", "")],
            Cover::Package(None),
            Err("no Cargo.toml with a [package] at or above crates/app/tests/jin.toml: name the package with \
                 `package`, -p or --manifest-path, or use a path cover"),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, cover, expected) in rows {
        let check = Check::new("example".into(), "crates/app/tests/jin.toml".into(), vec!["true".into()], Kind::Test, cover);
        let got = package_folders(&TestReader { entries, refused: vec![] }, &check)
            .map(|folders| folders.into_iter().collect::<Vec<_>>())
            .map_err(|e| e.to_string());
        let expected = expected.map(|folders| folders.into_iter().map(str::to_owned).collect()).map_err(str::to_owned);
        if got != expected {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
