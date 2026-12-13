use std::path::Path;

use checks::{Check, Cover, Kind};

use super::reach_command_or_reason::reach_command_or_reason;

pub(super) fn check(kind: Kind, runner: Option<&str>, file: &str, run: &str) -> Check {
    let mut check = Check::new("example".into(), file.into(), words(run), kind, Cover::Repository);
    check.runner = runner.map(str::to_owned);
    check
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

const NO_MANIFEST: &str = "/nonexistent/jin-reach-root";

type Row<'a> = (Kind, Option<&'a str>, &'a str, &'a str, &'a str, Result<&'a str, &'a str>);

#[test]
fn reach_command_or_reason_narrows_the_run_to_the_files_under_the_checks_folder() {
    let rows: [Row<'_>; 14] = [
        (Kind::Test, Some("cargo"), "jin.toml", "cargo test", "tests/x.rs", Err("the runner cannot run a set of tests by name")),
        (Kind::Test, Some("pytest"), "jin.toml", "pytest -q", "tests/test_a.py", Ok("pytest -q tests/test_a.py")),
        (
            Kind::Test,
            Some("pytest"),
            "py/jin.toml",
            "pytest -q",
            "py/tests/test_a.py other/test_b.py",
            Ok("pytest -q tests/test_a.py"),
        ),
        (Kind::Test, Some("pytest"), "py/jin.toml", "pytest -q", "pyx/tests/test_a.py", Err("Ting names no test of the check")),
        (Kind::Test, Some("pytest"), "py/jin.toml", "pytest -q", "tests/test_a.py", Err("Ting names no test of the check")),
        (Kind::Test, Some("go"), "go/jin.toml", "go test ./...", "go/pkg/a_test.go", Ok("go test ./pkg")),
        (Kind::Test, Some("vitest"), "web/jin.toml", "vitest run", "web/a.test.ts", Ok("vitest run a.test.ts")),
        (Kind::Test, Some("go"), "jin.toml", "go test ./...", "pkg/a_test.go", Ok("go test ./pkg")),
        (Kind::Test, Some("vitest"), "jin.toml", "vitest run", "web/a.test.ts", Ok("vitest run web/a.test.ts")),
        (Kind::Test, Some("swift"), "jin.toml", "swift test", "Tests/AT/AT.swift", Err("the runner cannot run a set of tests by name")),
        (Kind::Test, Some("junit"), "jin.toml", "./gradlew test", "src/test/java/ATest.java", Err("the runner cannot run a set of tests by name")),
        (Kind::Command, None, "jin.toml", "cargo test", "tests/x.rs", Err("a command check runs whole")),
        (Kind::Measure, None, "jin.toml", "cargo bench", "benches/b.rs", Err("the runner cannot run a set of tests by name")),
        (Kind::Test, Some("go"), "go/jin.toml", "go test ./...", "other/a_test.go", Err("Ting names no test of the check")),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(kind, runner, file, run, files, expected)| {
            let got = reach_command_or_reason(&check(kind, runner, file, run), &words(files), Path::new(NO_MANIFEST));
            (got != expected.map(words).map_err(str::to_string)).then(|| format!("{runner:?} {kind:?} in {file}: {run} + [{files}] gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
