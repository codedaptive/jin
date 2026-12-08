use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::cover_refs_with;

fn check(cover: Cover) -> Check {
    Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover)
}

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, path.as_bytes().to_vec()) }
}

fn paths(list: &[&str]) -> Cover {
    Cover::Paths(list.iter().map(|path| path.to_string()).collect())
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|path| path.to_string()).collect()
}

fn text(path: &str, text: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, text.as_bytes().to_vec()) }
}

/// A cargo workspace: `app` depends on `core` by path, `other` stands alone, with a document under `docs`, and a
/// README and a submodule at the top.
fn workspace() -> Vec<CoverEntry> {
    let mut entries = vec![
        text("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        text("Cargo.lock", "lock"),
        text("README.md", "readme"),
        text("crates/app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\ncore = { path = \"../core\" }\n"),
        text("crates/app/out.xml", "results"),
        text("crates/app/src/lib.rs", "app"),
        text("crates/core/Cargo.toml", "[package]\nname = \"core\"\n"),
        text("crates/core/src/lib.rs", "core"),
        text("crates/other/Cargo.toml", "[package]\nname = \"other\"\n"),
        text("crates/other/src/lib.rs", "other"),
        text("docs/x.md", "x"),
    ];
    entries.push(CoverEntry {
        path: "vendor".into(),
        content: EntryContent::Submodule { commit: "abc".into(), uncommitted: Vec::new() },
    });
    entries
}

/// A row: its name, the check, the package paths given, the entries and the paths it covers.
type Row<'a> = (&'a str, Check, Option<Vec<String>>, &'a [CoverEntry], Vec<&'a str>);

#[test]
fn cover_refs_with_selects_what_the_check_or_the_given_package_paths_cover() {
    let mut entries: Vec<CoverEntry> =
        ["src/b/c.rs", "Cargo.lock", "src/a.rs", "srcx/d.rs", "tests/fix.txt", "run.sh", "out/results.xml"]
            .into_iter()
            .map(file)
            .collect();
    entries.push(CoverEntry {
        path: "vendor/lib".into(),
        content: EntryContent::Submodule { commit: "abc".into(), uncommitted: Vec::new() },
    });
    let all = vec![
        "src/b/c.rs",
        "Cargo.lock",
        "src/a.rs",
        "srcx/d.rs",
        "tests/fix.txt",
        "run.sh",
        "out/results.xml",
        "vendor/lib",
    ];
    let without_results =
        vec!["src/b/c.rs", "Cargo.lock", "src/a.rs", "srcx/d.rs", "tests/fix.txt", "run.sh", "vendor/lib"];
    let results = |c: Check| Check { results: Some("out/results.xml".into()), ..c };
    let workspace = workspace();
    let own: Vec<CoverEntry> =
        ["src/a.rs", "validation/jin/receipts/r.json", ".jin/lock", "validation/run.sh"].into_iter().map(file).collect();
    let pytest: Vec<CoverEntry> = ["tests/test_a.py", ".python-version", "src/x.py"].into_iter().map(file).collect();
    let app = Check { runner: Some("cargo".into()), ..check(Cover::Package(Some("app".into()))) };
    let app_paths = Some(names(&["Cargo.lock", "Cargo.toml", "crates/app", "crates/core"]));
    let rows: Vec<Row> = vec![
        ("repository", check(Cover::Repository), None, &entries, all.clone()),
        ("a folder", check(paths(&["src"])), None, &entries, vec!["src/b/c.rs", "src/a.rs"]),
        ("one file", check(paths(&["src/a.rs"])), None, &entries, vec!["src/a.rs"]),
        ("the top as .", check(paths(&["."])), None, &entries, all.clone()),
        ("also the top as .", Check { also: vec![".".into()], ..check(paths(&["src"])) }, None, &entries, all),
        ("a submodule covered", check(paths(&["vendor"])), None, &entries, vec!["vendor/lib"]),
        (
            "also and starts",
            Check { also: vec!["tests".into()], starts: Some("run.sh".into()), ..check(paths(&["src"])) },
            None,
            &entries,
            vec!["src/b/c.rs", "src/a.rs", "tests/fix.txt", "run.sh"],
        ),
        (
            "cargo pinning files",
            Check { runner: Some("cargo".into()), ..check(paths(&["src"])) },
            None,
            &entries,
            vec!["src/b/c.rs", "Cargo.lock", "src/a.rs"],
        ),
        (
            "another runner has no pinning files",
            Check { runner: Some("junit".into()), ..check(paths(&["src"])) },
            None,
            &entries,
            vec!["src/b/c.rs", "src/a.rs"],
        ),
        ("the results file, repository", results(check(Cover::Repository)), None, &entries, without_results),
        ("the results file, under a path", results(check(paths(&["out"]))), None, &entries, Vec::new()),
        ("ccjin's own folders, repository", check(Cover::Repository), None, &own, vec!["src/a.rs", "validation/run.sh"]),
        ("ccjin's own folders, the top as .", check(paths(&["."])), None, &own, vec!["src/a.rs", "validation/run.sh"]),
        (
            "pytest pinning files",
            Check { runner: Some("pytest".into()), ..check(paths(&["tests"])) },
            None,
            &pytest,
            vec!["tests/test_a.py", ".python-version"],
        ),
        (
            "a package's given paths: its folder, its path dependency's and the top files",
            app.clone(),
            app_paths.clone(),
            &workspace,
            vec![
                "Cargo.toml",
                "Cargo.lock",
                "crates/app/Cargo.toml",
                "crates/app/out.xml",
                "crates/app/src/lib.rs",
                "crates/core/Cargo.toml",
                "crates/core/src/lib.rs",
            ],
        ),
        (
            "the given paths, not the manifests in the entries: app's naming core does not add it",
            app.clone(),
            Some(names(&["Cargo.lock", "Cargo.toml", "crates/app"])),
            &workspace,
            vec!["Cargo.toml", "Cargo.lock", "crates/app/Cargo.toml", "crates/app/out.xml", "crates/app/src/lib.rs"],
        ),
        (
            "the results file, package",
            Check { results: Some("crates/app/out.xml".into()), ..app.clone() },
            app_paths,
            &workspace,
            vec![
                "Cargo.toml",
                "Cargo.lock",
                "crates/app/Cargo.toml",
                "crates/app/src/lib.rs",
                "crates/core/Cargo.toml",
                "crates/core/src/lib.rs",
            ],
        ),
        (
            "a package given no paths: its also, the file it starts and its pinning files",
            Check { also: vec!["tests".into()], starts: Some("run.sh".into()), ..app.clone() },
            None,
            &entries,
            vec!["Cargo.lock", "tests/fix.txt", "run.sh"],
        ),
        (
            "a package at the top is the whole repository",
            app,
            Some(names(&[".", "Cargo.toml"])),
            &own,
            vec!["src/a.rs", "validation/run.sh"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, check, package, entries, expected) in rows {
        let got: Vec<&str> =
            cover_refs_with(&check, package.as_deref(), entries).into_iter().map(|entry| entry.path.as_str()).collect();
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
