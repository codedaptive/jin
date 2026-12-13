use checks::Kind;

use super::reach_command_or_reason_tests::check;
use super::reach_unplaced::reach_unplaced;

/// (kind, runner, run, globs expected).
type Row<'a> = (Kind, Option<&'a str>, &'a str, &'a [&'a str]);

#[test]
fn reach_unplaced_gives_the_files_each_runner_reads_by_name() {
    let rows: [Row<'_>; 8] = [
        (Kind::Test, Some("cargo"), "cargo test", &["build.rs", "Cargo.toml", ".cargo/config.toml", ".cargo/config"]),
        (
            Kind::Test,
            Some("pytest"),
            "pytest -q",
            &["conftest.py", "pytest.ini", ".pytest.ini", "pyproject.toml", "tox.ini", "setup.cfg"],
        ),
        (Kind::Test, Some("go"), "go test ./...", &["testdata/**"]),
        (
            Kind::Test,
            Some("vitest"),
            "vitest run",
            &["vitest.config.*", "vite.config.*", "vitest.workspace.*", "__snapshots__/**", "__mocks__/**"],
        ),
        (Kind::Test, Some("swift"), "swift test", &[]),
        (Kind::Test, Some("junit"), "./gradlew test", &[]),
        (Kind::Command, None, "make lint", &[]),
        (Kind::Measure, None, "cargo bench", &[]),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(kind, runner, run, expected)| {
            let got = reach_unplaced(&check(kind, runner, "jin.toml", run));
            (got != expected).then(|| format!("{runner:?} {kind:?} ({run}) gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
