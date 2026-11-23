use crate::cargo_package::CargoPackage;
use crate::read_cargo_package::read_cargo_package;
use crate::test_reader::TestReader;
use crate::EntryKind;

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

fn package(folder: &str, name: &str) -> (String, EntryKind, Vec<u8>) {
    file(&format!("{folder}/Cargo.toml"), format!("[package]\nname = \"{name}\"\n").as_bytes())
}

/// A folder, and the package read there as (name, lib, bins, integration), or the whole unresolved message.
type Row = (&'static str, Result<(&'static str, bool, bool, bool), &'static str>);

#[test]
fn read_cargo_package_reads_the_name_and_finds_each_kind_of_target() {
    let reader = TestReader {
        entries: vec![
            package("lib", "lib-only"),
            file("lib/src/lib.rs", b""),
            package("app", "app"),
            file("app/src/main.rs", b""),
            package("binx", "binx"),
            file("binx/src/bin/x.rs", b""),
            package("bintool", "bin_tool"),
            file("bintool/src/bin/tool/main.rs", b""),
            file("bintool/src/bin/notes.txt", b""),
            file("libtable/Cargo.toml", b"[package]\nname = \"libtable\"\n\n[lib]\npath = \"lib.rs\"\n"),
            file("libtable/lib.rs", b""),
            package("ita", "ita"),
            file("ita/src/lib.rs", b""),
            file("ita/tests/a.rs", b""),
            package("its", "its"),
            file("its/tests/suite/main.rs", b""),
            package("itx", "itx"),
            file("itx/src/main.rs", b""),
            file("itx/tests/data.txt", b""),
            file("itx/tests/fixtures/input.rs", b""),
            file("e2e/Cargo.toml", b"[package]\nname = \"e2e\"\n\n[[test]]\nname = \"e2e\"\npath = \"e2e.rs\"\n"),
            file("e2e/e2e.rs", b""),
            file("noname/Cargo.toml", b"[package]\nversion = \"0.1.0\"\n"),
            file("noname/src/lib.rs", b""),
            package("badname", "my pkg"),
            package("emptyname", ""),
            file("emptyname/src/lib.rs", b""),
            file("missing/src/lib.rs", b""),
        ],
        refused: vec![],
    };
    let rows: [Row; 13] = [
        ("lib", Ok(("lib-only", true, false, false))),
        ("app", Ok(("app", false, true, false))),
        ("binx", Ok(("binx", false, true, false))),
        ("bintool", Ok(("bin_tool", false, true, false))),
        ("libtable", Ok(("libtable", true, false, false))),
        ("ita", Ok(("ita", true, false, true))),
        ("its", Ok(("its", false, false, true))),
        ("itx", Ok(("itx", false, true, false))),
        ("e2e", Ok(("e2e", false, false, true))),
        ("noname", Err("noname/Cargo.toml has no [package] name: fix it, or write tensile.toml by hand")),
        (
            "badname",
            Err("badname/Cargo.toml names the package `my pkg`, which is not ASCII letters, digits, `-` and `_` \
                 (Cargo's package-name rule): fix it, or write tensile.toml by hand"),
        ),
        (
            "emptyname",
            Err("emptyname/Cargo.toml names the package ``, which is not ASCII letters, digits, `-` and `_` \
                 (Cargo's package-name rule): fix it, or write tensile.toml by hand"),
        ),
        (
            "missing",
            Err("the workspace member `missing` has no Cargo.toml: fix the members list, or write tensile.toml by hand"),
        ),
    ];
    let mut failures = Vec::new();
    for (folder, expected) in rows {
        let got = read_cargo_package(&reader, folder).map_err(|e| (e.to_string(), e.is_read_failure()));
        let want = expected
            .map(|(name, lib, bins, integration)| CargoPackage {
                name: name.to_owned(),
                folder: folder.to_owned(),
                lib,
                bins,
                integration,
            })
            .map_err(|message| (message.to_owned(), false));
        if got != want {
            failures.push(format!("{folder}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
