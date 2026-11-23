use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, Cover, Kind};

use super::reach_command::reach_command;

/// A check of `kind` run by `runner` with the words of `run`, declared in `file`, every other field at its plainest.
/// The reach tests share it: `run/test_check.rs` is private to `run`.
pub(super) fn check(kind: Kind, runner: Option<&str>, file: &str, run: &str) -> Check {
    Check {
        id: "example".into(),
        file: file.into(),
        line: 1,
        col: 1,
        run: words(run),
        kind,
        runner: runner.map(str::to_owned),
        cover: Cover::Repository,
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

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// The repository top every row is given: a folder that does not exist, so cargo finds no Cargo.toml there and gives
/// None. A cargo row that narrows needs a package on disk: tests/run_check/reach.rs has those.
const NO_MANIFEST: &str = "/nonexistent/tensile-reach-root";

/// (kind, runner, check file, run, files, run expected).
type Row<'a> = (Kind, Option<&'a str>, &'a str, &'a str, &'a str, Option<&'a str>);

#[test]
fn reach_command_narrows_the_run_to_the_files_under_the_checks_folder() {
    let rows: [Row<'_>; 13] = [
        (Kind::Test, Some("cargo"), "tensile.toml", "cargo test", "tests/x.rs", None),
        (Kind::Test, Some("pytest"), "tensile.toml", "pytest -q", "tests/test_a.py", Some("pytest -q tests/test_a.py")),
        (
            Kind::Test,
            Some("pytest"),
            "py/tensile.toml",
            "pytest -q",
            "py/tests/test_a.py other/test_b.py",
            Some("pytest -q tests/test_a.py"),
        ),
        (Kind::Test, Some("pytest"), "py/tensile.toml", "pytest -q", "pyx/tests/test_a.py", None),
        (Kind::Test, Some("pytest"), "py/tensile.toml", "pytest -q", "tests/test_a.py", None),
        (Kind::Test, Some("go"), "go/tensile.toml", "go test ./...", "go/pkg/a_test.go", Some("go test ./pkg")),
        (Kind::Test, Some("vitest"), "web/tensile.toml", "vitest run", "web/a.test.ts", Some("vitest run a.test.ts")),
        (Kind::Test, Some("go"), "tensile.toml", "go test ./...", "pkg/a_test.go", Some("go test ./pkg")),
        (Kind::Test, Some("vitest"), "tensile.toml", "vitest run", "web/a.test.ts", Some("vitest run web/a.test.ts")),
        (Kind::Test, Some("swift"), "tensile.toml", "swift test", "Tests/AT/AT.swift", None),
        (Kind::Test, Some("junit"), "tensile.toml", "./gradlew test", "src/test/java/ATest.java", None),
        (Kind::Command, None, "tensile.toml", "cargo test", "tests/x.rs", None),
        (Kind::Measure, None, "tensile.toml", "cargo bench", "benches/b.rs", None),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(kind, runner, file, run, files, expected)| {
            let got = reach_command(&check(kind, runner, file, run), &words(files), Path::new(NO_MANIFEST));
            (got != expected.map(words)).then(|| format!("{runner:?} {kind:?} in {file}: {run} + [{files}] gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
