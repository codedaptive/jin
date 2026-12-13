use checks::Kind;

use super::reach_command_or_reason_tests::check;
use super::reach_filter::reach_filter;

#[test]
fn reach_filter_gives_no_glob_for_any_runner() {
    let rows: [(Kind, Option<&str>, &str); 8] = [
        (Kind::Test, Some("cargo"), "cargo test"),
        (Kind::Test, Some("pytest"), "pytest -q"),
        (Kind::Test, Some("go"), "go test ./..."),
        (Kind::Test, Some("vitest"), "vitest run"),
        (Kind::Test, Some("swift"), "swift test"),
        (Kind::Test, Some("junit"), "./gradlew test"),
        (Kind::Command, None, "make lint"),
        (Kind::Measure, None, "cargo bench"),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(kind, runner, run)| {
            let got = reach_filter(&check(kind, runner, "jin.toml", run));
            got.map(|glob| format!("{runner:?} {kind:?} ({run}) gave {glob}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
