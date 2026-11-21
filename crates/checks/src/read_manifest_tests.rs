use crate::read_manifest::read_manifest;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// The `[package] name` read, `None` for no manifest, or the whole error.
fn read_name(reader: &TestReader, folder: &str) -> Result<Option<String>, String> {
    read_manifest(reader, folder, |m| m["package"].get_ref()["name"].get_ref().as_str().unwrap_or("").to_owned())
}

#[test]
fn read_manifest_reads_the_folders_cargo_toml_or_names_the_fix() {
    let reader = TestReader {
        entries: vec![
            file("Cargo.toml", b"[package]\nname = \"top\"\n"),
            file("bad/Cargo.toml", b"[package\n"),
            file("bin/Cargo.toml", &[0xff, 0xfe]),
            ("link/Cargo.toml".into(), EntryKind::Link, b"../Cargo.toml".to_vec()),
            ("sub/Cargo.toml".into(), EntryKind::Folder, vec![]),
            file("refused/Cargo.toml", b"[package]\nname = \"hidden\"\n"),
            file("pkg/Cargo.toml", b"[package]\nname = \"core\"\n"),
            file("pkg/src/Cargo.toml.bak", b"x"),
        ],
        refused: vec!["refused/Cargo.toml"],
    };
    let fix = "name the paths in covers, or add them with also";
    let not_a_file = "is a link or a submodule, not a file, so the package cover cannot read it";
    let rows: [(&str, Result<Option<&str>, String>); 8] = [
        (".", Ok(Some("top"))),
        ("pkg", Ok(Some("core"))),
        ("pkg/src", Ok(None)),
        ("bin", Err(format!("bin/Cargo.toml is not UTF-8, so the package cover cannot read it: {fix}"))),
        ("link", Err(format!("link/Cargo.toml {not_a_file}: {fix}"))),
        ("sub", Err(format!("sub/Cargo.toml {not_a_file}: {fix}"))),
        ("refused", Err(format!("refused/Cargo.toml could not be read (refused): {fix}"))),
        ("bad", Err(String::new())),
    ];
    let mut failures = Vec::new();
    for (folder, expected) in rows {
        let got = read_name(&reader, folder);
        let matches = match (&got, &expected) {
            (Err(got), Err(want)) if want.is_empty() => {
                got.starts_with("bad/Cargo.toml is not valid TOML (") && got.ends_with(fix)
            }
            _ => got == expected.map(|name| name.map(str::to_owned)),
        };
        if !matches {
            failures.push(format!("{folder:?}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
