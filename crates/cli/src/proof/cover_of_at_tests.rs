use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::cover_of_at;

fn check(cover: Cover) -> Check {
    Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover)
}

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, path.as_bytes().to_vec()) }
}

fn paths(list: &[&str]) -> Cover {
    Cover::Paths(list.iter().map(|path| path.to_string()).collect())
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

/// A row: its name, the check, the entries and the paths it covers, or a part of the error.
type Row<'a> = (&'a str, Check, &'a [CoverEntry], Result<Vec<&'a str>, &'a str>);

#[test]
fn cover_of_at_selects_what_the_check_covers() {
    let mut entries: Vec<CoverEntry> =
        ["src/b/c.rs", "Cargo.lock", "src/a.rs", "srcx/d.rs", "tests/fix.txt", "run.sh", "out/results.xml"]
            .into_iter()
            .map(file)
            .collect();
    entries.push(CoverEntry {
        path: "vendor/lib".into(),
        content: EntryContent::Submodule { commit: "abc".into(), uncommitted: Vec::new() },
    });
    let without_results =
        vec!["src/b/c.rs", "Cargo.lock", "src/a.rs", "srcx/d.rs", "tests/fix.txt", "run.sh", "vendor/lib"];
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
    let results = |c: Check| Check { results: Some("out/results.xml".into()), ..c };
    let workspace = workspace();
    // The same workspace with `crates/core/Cargo.toml` an entry holding only its git id (not the empty blob's): a
    // reader with no top reads nothing from disk, so resolving `app` cannot read that manifest.
    let id_only: Vec<CoverEntry> = workspace
        .iter()
        .cloned()
        .map(|entry| match entry.path.as_str() {
            "crates/core/Cargo.toml" => CoverEntry {
                path: entry.path,
                content: EntryContent::File {
                    executable: false,
                    bytes: Vec::new(),
                    id: Some("0123456789abcdef0123456789abcdef01234567".into()),
                },
            },
            _ => entry,
        })
        .collect();
    let own_entries: Vec<CoverEntry> =
        ["src/a.rs", "validation/jin/receipts/r.json", ".jin/lock", "validation/run.sh"]
            .into_iter()
            .map(file)
            .collect();
    let pytest_entries: Vec<CoverEntry> = ["tests/test_a.py", ".python-version", "src/x.py"].into_iter().map(file).collect();
    let app = Check { runner: Some("cargo".into()), ..check(Cover::Package(Some("app".into()))) };
    let app_id_only = app.clone();
    let app_files = vec![
        "Cargo.toml",
        "Cargo.lock",
        "crates/app/Cargo.toml",
        "crates/app/out.xml",
        "crates/app/src/lib.rs",
        "crates/core/Cargo.toml",
        "crates/core/src/lib.rs",
    ];
    let paths_rows: Vec<(&str, Check, Vec<&str>)> = vec![
        ("repository", check(Cover::Repository), all.clone()),
        ("a folder", check(paths(&["src"])), vec!["src/b/c.rs", "src/a.rs"]),
        ("one file", check(paths(&["src/a.rs"])), vec!["src/a.rs"]),
        ("the top as .", check(paths(&["."])), all.clone()),
        ("also the top as .", Check { also: vec![".".into()], ..check(paths(&["src"])) }, all.clone()),
        ("a submodule covered", check(paths(&["vendor"])), vec!["vendor/lib"]),
        (
            "also and starts",
            Check { also: vec!["tests".into()], starts: Some("run.sh".into()), ..check(paths(&["src"])) },
            vec!["src/b/c.rs", "src/a.rs", "tests/fix.txt", "run.sh"],
        ),
        (
            "cargo pinning files",
            Check { runner: Some("cargo".into()), ..check(paths(&["src"])) },
            vec!["src/b/c.rs", "Cargo.lock", "src/a.rs"],
        ),
        (
            "another runner has no pinning files",
            Check { runner: Some("junit".into()), ..check(paths(&["src"])) },
            vec!["src/b/c.rs", "src/a.rs"],
        ),
        ("the results file, repository", results(check(Cover::Repository)), without_results),
        ("the results file, under a path", results(check(paths(&["out"]))), Vec::new()),
    ];
    let mut rows: Vec<Row> =
        paths_rows.into_iter().map(|(name, check, expected)| (name, check, entries.as_slice(), Ok(expected))).collect();
    rows.extend([
        (
            "ccjin's own folders, repository",
            check(Cover::Repository),
            own_entries.as_slice(),
            Ok(vec!["src/a.rs", "validation/run.sh"]),
        ),
        (
            "ccjin's own folders, the top as .",
            check(paths(&["."])),
            own_entries.as_slice(),
            Ok(vec!["src/a.rs", "validation/run.sh"]),
        ),
        (
            "pytest pinning files",
            Check { runner: Some("pytest".into()), ..check(paths(&["tests"])) },
            pytest_entries.as_slice(),
            Ok(vec!["tests/test_a.py", ".python-version"]),
        ),
        ("a named package, its path dependency and the top files", app.clone(), workspace.as_slice(), Ok(app_files)),
        (
            "the results file, package",
            Check { results: Some("crates/app/out.xml".into()), ..app.clone() },
            workspace.as_slice(),
            Ok(vec![
                "Cargo.toml",
                "Cargo.lock",
                "crates/app/Cargo.toml",
                "crates/app/src/lib.rs",
                "crates/core/Cargo.toml",
                "crates/core/src/lib.rs",
            ]),
        ),
        (
            "a package under another runner",
            Check { runner: Some("junit".into()), ..app },
            workspace.as_slice(),
            Err("only the cargo runner can read"),
        ),
        ("a manifest holding only its id, no top", app_id_only, id_only.as_slice(), Err("holds only its git id")),
    ]);
    for (name, check, entries, expected) in rows {
        match (cover_of_at(&runners::EntriesReader::new(entries), &check, entries), expected) {
            (Ok(got), Ok(expected)) => {
                assert_eq!(got.into_iter().map(|entry| entry.path).collect::<Vec<_>>(), expected, "{name}")
            }
            (Err(why), Err(part)) => assert!(why.contains(part), "{name}: {why}"),
            (got, expected) => panic!("{name}: got {got:?}, expected {expected:?}"),
        }
    }
}
