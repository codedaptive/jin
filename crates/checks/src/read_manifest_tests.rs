use crate::read_manifest::read_manifest;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// A folder, and the name it reads or the whole error with whether it is a read failure.
type Row = (&'static str, Result<Option<&'static str>, (String, bool)>);

/// The `[package] name` read, `None` for no manifest, or the whole error and whether it is a read failure.
fn read_name(reader: &TestReader, folder: &str) -> Result<Option<String>, (String, bool)> {
    read_manifest(reader, folder, |m| m["package"].get_ref()["name"].get_ref().as_str().unwrap_or("").to_owned())
        .map_err(|e| (e.to_string(), e.is_read_failure()))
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
    let read_fix = "check that git can read the repository, then run again";
    let not_a_file = "is a link or a submodule, not a file, so the package cover cannot read it";
    let rows: [Row; 8] = [
        (".", Ok(Some("top"))),
        ("pkg", Ok(Some("core"))),
        ("pkg/src", Ok(None)),
        ("bin", Err((format!("bin/Cargo.toml is not UTF-8, so the package cover cannot read it: {fix}"), false))),
        ("link", Err((format!("link/Cargo.toml {not_a_file}: {fix}"), false))),
        ("sub", Err((format!("sub/Cargo.toml {not_a_file}: {fix}"), false))),
        ("refused", Err((format!("refused/Cargo.toml could not be read (refused): {read_fix}"), true))),
        ("bad", Err((String::new(), false))),
    ];
    let mut failures = Vec::new();
    for (folder, expected) in rows {
        let got = read_name(&reader, folder);
        let matches = match (&got, &expected) {
            (Err((got, got_read)), Err((want, want_read))) if want.is_empty() => {
                got.starts_with("bad/Cargo.toml is not valid TOML (") && got.ends_with(fix) && got_read == want_read
            }
            _ => got == expected.map(|name| name.map(str::to_owned)),
        };
        if !matches {
            failures.push(format!("{folder:?}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
