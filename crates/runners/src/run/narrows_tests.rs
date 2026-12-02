use checks::Kind;

use super::narrows::narrows;
use super::test_check::check;

/// One case: the check's kind, runner and words, the names asked for, and whether the run narrows.
struct Row {
    case: &'static str,
    kind: Kind,
    runner: Option<&'static str>,
    run: &'static [&'static str],
    names: &'static [&'static str],
    narrows: bool,
}

fn row(
    case: &'static str,
    kind: Kind,
    runner: Option<&'static str>,
    run: &'static [&'static str],
    names: &'static [&'static str],
    narrows: bool,
) -> Row {
    Row { case, kind, runner, run, names, narrows }
}

#[test]
fn a_run_narrows_only_when_its_runner_can_build_the_named_set() {
    let cargo = Some("cargo");
    let rows = [
        row("cargo test, one name", Kind::Test, cargo, &["cargo", "test"], &["adds"], true),
        row("cargo test, --failed's names", Kind::Test, cargo, &["cargo", "test"], &["adds", "subtracts"], true),
        row("junit runs whole", Kind::Test, Some("junit"), &["./gradlew", "test"], &["adds"], false),
        row("cargo under make runs whole", Kind::Test, cargo, &["make", "test"], &["adds"], false),
        row("a command check runs whole", Kind::Command, None, &["make", "lint"], &["adds"], false),
        row("no names, no narrowing", Kind::Test, cargo, &["cargo", "test"], &[], false),
    ];
    for row in rows {
        let names: Vec<String> = row.names.iter().map(|name| (*name).to_string()).collect();
        assert_eq!(narrows(&check(row.kind, row.runner, row.run), &names), row.narrows, "{}", row.case);
    }
}
