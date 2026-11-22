use std::collections::BTreeMap;

use crate::find_package::find_package;
use crate::test_reader::TestReader;
use crate::{Check, Cover, EntryKind, Kind};

/// A cargo check declared in `file`, covering `package`.
fn package_check(package: Option<&str>, file: &str) -> Check {
    Check {
        id: "example".into(),
        file: file.into(),
        line: 1,
        col: 1,
        run: vec!["true".into()],
        kind: Kind::Test,
        runner: Some("cargo".into()),
        cover: Cover::Package(package.map(str::to_owned)),
        starts: None,
        also: vec![],
        outside: vec![],
        ignore: vec![],
        env: BTreeMap::new(),
        tools: vec![],
        level: None,
        limit_secs: None,
        results: None,
        broken_when: vec![],
        platforms: vec![],
        fresh: None,
        parallel: false,
        signed: false,
    }
}

fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}

/// A case's name, the cover's `package`, the check's file, whether the unreadable `crates/broken/Cargo.toml` is
/// there too, the paths the reader refuses, and the expected folder or error with whether it is a read failure.
type Row = (&'static str, Option<&'static str>, &'static str, bool, &'static [&'static str], Result<&'static str, (String, bool)>);

#[test]
fn find_package_finds_the_named_or_nearest_package_or_names_the_fix() {
    let readable = [
        file("Cargo.toml", b"[workspace]\nmembers = [\"crates/*\"]\n"),
        file("crates/app/Cargo.toml", b"[package]\nname = \"app\"\n"),
        file("crates/app/tests/tensile.toml", b""),
        file("crates/core/Cargo.toml", b"[package]\nname = \"core\"\n"),
        file("new/core/Cargo.toml", b"[package]\nname = \"twin\"\n"),
        file("old/core/Cargo.toml", b"[package]\nname = \"twin\"\n"),
        file("tools/tensile.toml", b""),
    ];
    let broken = file("crates/broken/Cargo.toml", &[0xff, 0xfe]);
    let fix = "name the paths in covers, or add them with also";
    let read_fix = "check that git can read the repository, then run again";
    let app_test = "crates/app/tests/tensile.toml";
    let tools = "tools/tensile.toml";
    let rows: [Row; 8] = [
        ("named core, from anywhere", Some("core"), tools, false, &[], Ok("crates/core")),
        ("nearest, from a subfolder of the package", None, app_test, false, &[], Ok("crates/app")),
        (
            "named, in no manifest",
            Some("gone"),
            tools,
            false,
            &[],
            Err((format!("no Cargo.toml git sees has a package named `gone`: {fix}"), false)),
        ),
        (
            "named, in two folders",
            Some("twin"),
            tools,
            false,
            &[],
            Err((format!("the package `twin` is in both new/core/Cargo.toml and old/core/Cargo.toml: {fix}"), false)),
        ),
        (
            "nearest, only a workspace above",
            None,
            tools,
            false,
            &[],
            Err((
                "no Cargo.toml with a [package] at or above tools/tensile.toml: name the package with `package`, \
                 or use a path cover"
                    .into(),
                false,
            )),
        ),
        ("named, an unrelated unreadable manifest skipped", Some("app"), tools, true, &[], Ok("crates/app")),
        (
            "named, its own manifest unreadable",
            Some("broken"),
            tools,
            true,
            &[],
            Err((
                format!(
                    "no readable Cargo.toml names the package `broken`, and crates/broken/Cargo.toml is not UTF-8, so \
                     the package cover cannot read it: fix them, or {fix}"
                ),
                false,
            )),
        ),
        (
            "named, a manifest git could not read",
            Some("app"),
            tools,
            false,
            &["crates/core/Cargo.toml"],
            Err((format!("crates/core/Cargo.toml could not be read (refused): {read_fix}"), true)),
        ),
    ];
    let mut failures = Vec::new();
    for (name, package, check_file, with_broken, refused, expected) in rows {
        let mut entries = readable.to_vec();
        if with_broken {
            entries.insert(3, broken.clone());
        }
        let reader = TestReader { entries, refused: refused.to_vec() };
        let got = find_package(&reader, &package_check(package, check_file)).map_err(|e| (e.to_string(), e.is_read_failure()));
        if got != expected.map(str::to_owned) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
