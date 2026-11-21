use receipts::{CoverEntry, EntryContent};

use super::read_manifest::read_manifest;

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: bytes.to_vec() } }
}

/// The `[package] name` read, `None` for no manifest, or the whole error.
fn read_name(entries: &[CoverEntry], folder: &str) -> Result<Option<String>, String> {
    let manifest = read_manifest(entries, folder)?;
    Ok(manifest.map(|m| m["package"].get_ref()["name"].get_ref().as_str().unwrap_or("").to_owned()))
}

#[test]
fn read_manifest_reads_the_folders_cargo_toml_or_names_the_fix() {
    let entries = [
        file("Cargo.toml", b"[package]\nname = \"top\"\n"),
        file("bad/Cargo.toml", b"[package\n"),
        file("bin/Cargo.toml", &[0xff, 0xfe]),
        CoverEntry { path: "link/Cargo.toml".into(), content: EntryContent::Link { target: "../Cargo.toml".into() } },
        file("pkg/Cargo.toml", b"[package]\nname = \"core\"\n"),
        file("pkg/src/Cargo.toml.bak", b"x"),
    ];
    let fix = "name the paths in covers, or add them with also";
    let rows: [(&str, Result<Option<&str>, String>); 6] = [
        ("", Ok(Some("top"))),
        ("pkg", Ok(Some("core"))),
        ("pkg/src", Ok(None)),
        ("bin", Err(format!("bin/Cargo.toml is not UTF-8, so the package cover cannot read it: {fix}"))),
        (
            "link",
            Err(format!("link/Cargo.toml is a link or a submodule, not a file, so the package cover cannot read it: {fix}")),
        ),
        ("bad", Err(String::new())),
    ];
    let mut failures = Vec::new();
    for (folder, expected) in rows {
        let got = read_name(&entries, folder);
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
