use checks::Kind;

use super::narrowed_words::narrowed_words;
use super::test_check::check;

/// One case: the check's kind, runner and words, the names asked for, and the narrowed words expected.
struct Row {
    case: &'static str,
    kind: Kind,
    runner: Option<&'static str>,
    run: &'static [&'static str],
    names: &'static [&'static str],
    expected: Option<&'static [&'static str]>,
}

#[test]
fn narrowed_words_gives_the_runners_named_set_command_or_none() {
    let cargo = Some("cargo");
    let cargo_test: &[&str] = &["cargo", "test"];
    let rows = [
        Row {
            case: "a command check",
            kind: Kind::Command,
            runner: None,
            run: &["make", "lint"],
            names: &["adds"],
            expected: None,
        },
        Row {
            case: "a test check with no runner",
            kind: Kind::Test,
            runner: None,
            run: cargo_test,
            names: &["adds"],
            expected: None,
        },
        Row {
            case: "an unknown runner",
            kind: Kind::Test,
            runner: Some("no-such-runner"),
            run: cargo_test,
            names: &["adds"],
            expected: None,
        },
        Row {
            case: "junit",
            kind: Kind::Test,
            runner: Some("junit"),
            run: &["./gradlew", "test"],
            names: &["adds"],
            expected: None,
        },
        Row {
            case: "cargo test, one name",
            kind: Kind::Test,
            runner: cargo,
            run: cargo_test,
            names: &["adds"],
            expected: Some(&["cargo", "test", "--", "adds", "--exact"]),
        },
        Row {
            case: "cargo under make",
            kind: Kind::Test,
            runner: cargo,
            run: &["make", "test"],
            names: &["adds"],
            expected: None,
        },
        Row {
            case: "cargo with no names",
            kind: Kind::Test,
            runner: cargo,
            run: cargo_test,
            names: &[],
            expected: None,
        },
    ];
    for row in rows {
        let names: Vec<String> = row.names.iter().map(|name| (*name).to_string()).collect();
        let expected = row.expected.map(|words| words.iter().map(|word| (*word).to_string()).collect::<Vec<_>>());
        assert_eq!(narrowed_words(&check(row.kind, row.runner, row.run), &names), expected, "{}", row.case);
    }
}
