use std::collections::BTreeMap;

use crate::test_reader::TestReader;
use crate::{package_cover, Check, Cover, EntryKind, Kind};

type Entry = (String, EntryKind, Vec<u8>);

/// A check with only its id, file, cover and runner set.
fn cover_check(cover: Cover, runner: Option<&str>, file: &str) -> Check {
    Check {
        id: "example".into(),
        file: file.into(),
        line: 1,
        col: 1,
        run: vec!["true".into()],
        kind: Kind::Test,
        runner: runner.map(str::to_owned),
        cover,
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

fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

fn package(folder: &str, deps: &str) -> Entry {
    file(&format!("{folder}/Cargo.toml"), &format!("[package]\nname = \"{}\"\n{deps}", folder.rsplit('/').next().unwrap_or("")))
}

/// A workspace where app depends on mid, mid on leaf (a chain of two) and leaf back on mid (a cycle); other is not
/// depended on. At the top: files, a link, `.md` files in two cases and a submodule; below it, a folder's own `.md`
/// file.
fn workspace() -> Vec<Entry> {
    vec![
        file("CHANGES.MD", "c"),
        file("Cargo.lock", "lock"),
        file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        file("README.md", "r"),
        ("config".into(), EntryKind::Link, b"crates/app".to_vec()),
        package("crates/app", "[dependencies]\nmid = { path = \"../mid\" }\n"),
        file("crates/app/tests/tensile.toml", ""),
        package("crates/leaf", "[dev-dependencies]\nmid = { path = \"../mid\" }\n"),
        package("crates/mid", "[build-dependencies]\nleaf = { path = \"../leaf\" }\n"),
        package("crates/other", ""),
        file("docs/guide.md", "g"),
        ("vendor".into(), EntryKind::Folder, vec![]),
        file("tensile.toml", ""),
    ]
}

/// A case's name, cover, runner, check file and entries, and the expected paths or error.
type Row = (&'static str, Cover, Option<&'static str>, &'static str, Vec<Entry>, Result<Vec<String>, String>);

#[test]
fn package_cover_is_the_package_its_path_dependencies_and_the_top_files() {
    let top = ["Cargo.lock", "Cargo.toml", "config", "tensile.toml"];
    let with_top = |folders: &[&'static str]| -> Vec<String> {
        let mut all: Vec<String> = folders.iter().chain(&top).map(|p| (*p).to_owned()).collect();
        all.sort();
        all
    };
    let mut broken = workspace();
    for entry in &mut broken {
        match entry.0.as_str() {
            "crates/mid/Cargo.toml" => *entry = package("crates/mid", "[dependencies]\nother = { path = \"../other\" }\n"),
            "crates/other/Cargo.toml" => *entry = file("crates/other/Cargo.toml", "[package\n"),
            _ => {}
        }
    }
    let top_package = |others: &[&str]| -> Vec<Entry> {
        let mut entries = vec![file("Cargo.toml", "[package]\nname = \"top\"\n")];
        entries.extend(others.iter().map(|name| file(name, "x")));
        entries
    };
    let fix = "name the paths in covers, or add them with also";
    let not_package = "check `example` does not have covers = \"package\"";
    let rows: [Row; 10] = [
        (
            "the nearest package, its chain of path deps",
            Cover::Package(None),
            Some("cargo"),
            "crates/app/tests/tensile.toml",
            workspace(),
            Ok(with_top(&["crates/app", "crates/leaf", "crates/mid"])),
        ),
        (
            "a single package by name",
            Cover::Package(Some("other".into())),
            Some("cargo"),
            "tensile.toml",
            workspace(),
            Ok(with_top(&["crates/other"])),
        ),
        (
            "a missing package",
            Cover::Package(Some("gone".into())),
            Some("cargo"),
            "tensile.toml",
            workspace(),
            Err(format!("no Cargo.toml git sees has a package named `gone`: {fix}")),
        ),
        (
            "an unreadable manifest on the way",
            Cover::Package(None),
            Some("cargo"),
            "crates/app/tests/tensile.toml",
            broken,
            Err(String::from("crates/other/Cargo.toml is not valid TOML (")),
        ),
        (
            "a runner other than cargo",
            Cover::Package(None),
            Some("junit"),
            "crates/app/tests/tensile.toml",
            workspace(),
            Err("check `example` has covers = \"package\", which only the cargo runner can read: use a path cover".into()),
        ),
        (
            "a package at the top",
            Cover::Package(None),
            Some("cargo"),
            "tensile.toml",
            vec![file("Cargo.toml", "[package]\nname = \"top\"\n"), file("README.md", "r")],
            Ok(vec![".".into(), "Cargo.toml".into()]),
        ),
        (
            "a .md name in any case is left out, .mdx is kept",
            Cover::Package(None),
            Some("cargo"),
            "tensile.toml",
            top_package(&["README.MD", "Notes.Md", "notes.mdx"]),
            Ok(vec![".".into(), "Cargo.toml".into(), "notes.mdx".into()]),
        ),
        ("a repository cover", Cover::Repository, Some("cargo"), "tensile.toml", workspace(), Err(not_package.into())),
        (
            "a path cover",
            Cover::Paths(vec!["crates/app".into()]),
            Some("cargo"),
            "tensile.toml",
            workspace(),
            Err(not_package.into()),
        ),
        (
            "a path cover with another runner",
            Cover::Paths(vec!["crates/app".into()]),
            Some("junit"),
            "tensile.toml",
            workspace(),
            Err(not_package.into()),
        ),
    ];
    let mut failures = Vec::new();
    for (name, cover, runner, check_file, entries, expected) in rows {
        let check = cover_check(cover, runner, check_file);
        let got = package_cover(&check, &TestReader { entries, refused: vec![] });
        let matches = match (&got, &expected) {
            (Err(got), Err(want)) if want.ends_with('(') => got.starts_with(want.as_str()) && got.ends_with(fix),
            _ => got == expected,
        };
        if !matches {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
