use checks::{Check, Kind};

use super::adhoc_check;
use super::fixture_check::check;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

#[test]
fn adhoc_check_runs_the_words_over_the_whole_repository() {
    let rows: Vec<(&str, Vec<String>, Check)> = vec![
        (
            "a cargo test is a test check run by cargo",
            words(&["cargo", "test", "-p", "store"]),
            Check {
                id: "cargo test -p store".into(),
                run: words(&["cargo", "test", "-p", "store"]),
                kind: Kind::Test,
                runner: Some("cargo".into()),
                ..check()
            },
        ),
        (
            "pytest by its path is a test check run by pytest",
            words(&["/usr/bin/pytest", "tests"]),
            Check {
                id: "/usr/bin/pytest tests".into(),
                run: words(&["/usr/bin/pytest", "tests"]),
                kind: Kind::Test,
                runner: Some("pytest".into()),
                ..check()
            },
        ),
        (
            "pytest by its Windows path is a test check run by pytest",
            words(&[r"C:\Python312\Scripts\pytest.exe", "tests"]),
            Check {
                id: r"C:\Python312\Scripts\pytest.exe tests".into(),
                run: words(&[r"C:\Python312\Scripts\pytest.exe", "tests"]),
                kind: Kind::Test,
                runner: Some("pytest".into()),
                ..check()
            },
        ),
        (
            "a command with no runner is a command check, its words kept apart",
            words(&["sh", "-c", "exit 0"]),
            Check {
                id: "sh -c exit 0".into(),
                run: words(&["sh", "-c", "exit 0"]),
                kind: Kind::Command,
                runner: None,
                ..check()
            },
        ),
    ];
    for (name, given, expected) in rows {
        assert_eq!(adhoc_check(&given), expected, "{name}");
    }
}
