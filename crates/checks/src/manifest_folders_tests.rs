use crate::manifest_folders::manifest_folders;
use crate::test_reader::TestReader;
use crate::EntryKind;

type Entry = (String, EntryKind, Vec<u8>);

fn entry(path: &str, kind: EntryKind) -> Entry {
    (path.into(), kind, b"[package]\nname = \"x\"\n".to_vec())
}

#[test]
fn manifest_folders_finds_every_cargo_toml_from_the_top_down() {
    use EntryKind::{File, Folder, Link};
    let rows: [(&str, Vec<Entry>, Vec<&str>); 3] = [
        (
            "nested folders, a link counted, a submodule listed empty",
            vec![
                entry("Cargo.toml", File),
                entry("Cargo.toml.bak", File),
                entry("crates/app/Cargo.toml", File),
                entry("crates/app/src/main.rs", File),
                entry("crates/app/deep/er/Cargo.toml", File),
                entry("linked/Cargo.toml", Link),
                entry("docs/guide.md", File),
                entry("vendor", Folder),
            ],
            vec![".", "crates/app", "crates/app/deep/er", "linked"],
        ),
        ("no manifest anywhere", vec![entry("src/lib.rs", File), entry("README.md", File)], vec![]),
        ("only below the top", vec![entry("b/Cargo.toml", File), entry("a/Cargo.toml", File)], vec!["a", "b"]),
    ];
    let mut failures = Vec::new();
    for (name, entries, expected) in rows {
        let got = manifest_folders(&TestReader { entries, refused: vec![] });
        if got != Ok(expected.iter().map(|folder| (*folder).to_owned()).collect()) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
