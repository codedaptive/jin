use checks::Cover;
use receipts::{CoverEntry, EntryContent};

use super::super::cover_check::cover_check;
use super::package_cover::package_cover;

fn file(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: text.as_bytes().to_vec() } }
}

fn package(folder: &str, deps: &str) -> CoverEntry {
    file(&format!("{folder}/Cargo.toml"), &format!("[package]\nname = \"{}\"\n{deps}", folder.rsplit('/').next().unwrap_or("")))
}

/// A workspace where app depends on mid, mid on leaf (a chain of two) and leaf back on mid (a cycle); other is not
/// depended on. At the top: files, a link, `.md` files in two cases and a folder's own `.md` file.
fn workspace() -> Vec<CoverEntry> {
    vec![
        file("CHANGES.MD", "c"),
        file("Cargo.lock", "lock"),
        file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        file("README.md", "r"),
        CoverEntry { path: "config".into(), content: EntryContent::Link { target: "crates/app".into() } },
        package("crates/app", "[dependencies]\nmid = { path = \"../mid\" }\n"),
        file("crates/app/tests/tensile.toml", ""),
        package("crates/leaf", "[dev-dependencies]\nmid = { path = \"../mid\" }\n"),
        package("crates/mid", "[build-dependencies]\nleaf = { path = \"../leaf\" }\n"),
        package("crates/other", ""),
        file("docs/guide.md", "g"),
        CoverEntry { path: "vendor".into(), content: EntryContent::Submodule { commit: "c0".into(), uncommitted: vec![] } },
        file("tensile.toml", ""),
    ]
}

/// A case's name, cover, runner, check file and entries, and the expected paths or error.
type Row = (&'static str, Cover, Option<&'static str>, &'static str, Vec<CoverEntry>, Result<Vec<String>, String>);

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
        match entry.path.as_str() {
            "crates/mid/Cargo.toml" => *entry = package("crates/mid", "[dependencies]\nother = { path = \"../other\" }\n"),
            "crates/other/Cargo.toml" => *entry = file("crates/other/Cargo.toml", "[package\n"),
            _ => {}
        }
    }
    let fix = "name the paths in covers, or add them with also";
    let rows: [Row; 6] = [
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
            Ok(vec![String::new(), "Cargo.toml".into()]),
        ),
    ];
    let mut failures = Vec::new();
    for (name, cover, runner, check_file, entries, expected) in rows {
        let mut check = cover_check(cover, runner);
        check.file = check_file.into();
        let got = package_cover(&entries, &check);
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
