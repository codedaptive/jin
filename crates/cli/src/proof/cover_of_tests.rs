use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::cover_of;

fn check(cover: Cover) -> Check {
    Check {
        id: "unit".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["make".into(), "test".into()],
        kind: Kind::Test,
        runner: None,
        cover,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: path.as_bytes().to_vec() } }
}

fn paths(list: &[&str]) -> Cover {
    Cover::Paths(list.iter().map(|path| path.to_string()).collect())
}

/// A row: its name, the check and the paths it covers.
type Row<'a> = (&'a str, Check, Vec<&'a str>);

#[test]
fn cover_of_selects_what_the_check_covers() {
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
    let rows: Vec<Row> = vec![
        ("repository", check(Cover::Repository), all.clone()),
        ("package", check(Cover::Package(None)), all.clone()),
        ("a folder", check(paths(&["src"])), vec!["src/b/c.rs", "src/a.rs"]),
        ("a folder with a slash", check(paths(&["src/"])), vec!["src/b/c.rs", "src/a.rs"]),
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
        ("the results file, repository", results(check(Cover::Repository)), without_results.clone()),
        ("the results file, package", results(check(Cover::Package(None))), without_results),
        ("the results file, under a path", results(check(paths(&["out"]))), Vec::new()),
    ];
    for (name, check, expected) in rows {
        let got: Vec<String> = cover_of(&check, &entries).into_iter().map(|entry| entry.path).collect();
        assert_eq!(got, expected, "{name}");
    }
}
