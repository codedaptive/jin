use checks::Cover;
use receipts::{CoverEntry, EntryContent};

use super::super::cover_check::cover_check;
use super::find_package::find_package;

fn file(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: text.as_bytes().to_vec() } }
}

/// A case's name, the cover's `package`, the check's file, whether the unreadable `crates/broken/Cargo.toml` is
/// there too, and the expected folder or error.
type Row = (&'static str, Option<&'static str>, &'static str, bool, Result<&'static str, String>);

#[test]
fn find_package_finds_the_named_or_nearest_package_or_names_the_fix() {
    let readable = [
        file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        file("crates/app/Cargo.toml", "[package]\nname = \"app\"\n"),
        file("crates/app/tests/tensile.toml", ""),
        file("crates/core/Cargo.toml", "[package]\nname = \"core\"\n"),
        file("new/core/Cargo.toml", "[package]\nname = \"twin\"\n"),
        file("old/core/Cargo.toml", "[package]\nname = \"twin\"\n"),
        file("tools/tensile.toml", ""),
    ];
    let broken = CoverEntry {
        path: "crates/broken/Cargo.toml".into(),
        content: EntryContent::File { executable: false, bytes: vec![0xff, 0xfe] },
    };
    let fix = "name the paths in covers, or add them with also";
    let app_test = "crates/app/tests/tensile.toml";
    let tools = "tools/tensile.toml";
    let rows: [Row; 7] = [
        ("named core, from anywhere", Some("core"), tools, false, Ok("crates/core")),
        ("nearest, from a subfolder of the package", None, app_test, false, Ok("crates/app")),
        (
            "named, in no manifest",
            Some("gone"),
            tools,
            false,
            Err(format!("no Cargo.toml git sees has a package named `gone`: {fix}")),
        ),
        (
            "named, in two folders",
            Some("twin"),
            tools,
            false,
            Err(format!("the package `twin` is in both new/core/Cargo.toml and old/core/Cargo.toml: {fix}")),
        ),
        (
            "nearest, only a workspace above",
            None,
            tools,
            false,
            Err("no Cargo.toml with a [package] at or above tools/tensile.toml: name the package with `package`, \
                 or use a path cover"
                .into()),
        ),
        ("named, an unrelated unreadable manifest skipped", Some("app"), tools, true, Ok("crates/app")),
        (
            "named, its own manifest unreadable",
            Some("broken"),
            tools,
            true,
            Err(format!(
                "no readable Cargo.toml names the package `broken`, and crates/broken/Cargo.toml is not UTF-8, so the \
                 package cover cannot read it: fix them, or {fix}"
            )),
        ),
    ];
    let mut failures = Vec::new();
    for (name, package, check_file, with_broken, expected) in rows {
        let mut entries = readable.to_vec();
        if with_broken {
            entries.insert(3, broken.clone());
        }
        let mut check = cover_check(Cover::Package(package.map(str::to_owned)), Some("cargo"));
        check.file = check_file.into();
        let got = find_package(&entries, &check);
        if got != expected.map(str::to_owned) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
