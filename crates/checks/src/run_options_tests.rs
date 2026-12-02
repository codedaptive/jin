use crate::run_options::run_options;

/// A case's name, the run's words, and the expected options (each a word and its value) or the error.
type Row = (&'static str, &'static [&'static str], Result<Vec<(&'static str, Option<&'static str>)>, &'static str>);

#[test]
fn run_options_gives_each_word_and_the_package_options_values() {
    let rows: [Row; 8] = [
        ("program only", &["cargo"], Ok(vec![])),
        (
            "values by the next word and by =",
            &["cargo", "test", "-p", "a", "--package=b", "--manifest-path", "x/Cargo.toml", "--lib"],
            Ok(vec![("test", None), ("-p", Some("a")), ("--package", Some("b")), ("--manifest-path", Some("x/Cargo.toml")), ("--lib", None)]),
        ),
        ("stops at --", &["cargo", "test", "--workspace", "--", "-p", "x"], Ok(vec![("test", None), ("--workspace", None)])),
        ("-p as the last word", &["cargo", "test", "-p"], Err("-p has no value")),
        ("--package before --", &["cargo", "test", "--package", "--", "a"], Err("--package has no value")),
        ("an empty = value", &["cargo", "test", "--manifest-path="], Err("--manifest-path has no value")),
        (
            "--exclude by the next word and by =",
            &["cargo", "test", "--workspace", "--exclude", "a", "--exclude=b*"],
            Ok(vec![("test", None), ("--workspace", None), ("--exclude", Some("a")), ("--exclude", Some("b*"))]),
        ),
        ("--exclude as the last word", &["cargo", "test", "--workspace", "--exclude"], Err("--exclude has no value")),
    ];
    let mut failures = Vec::new();
    for (name, run, expected) in rows {
        let run: Vec<String> = run.iter().map(|word| (*word).to_owned()).collect();
        let got = run_options(&run);
        if got != expected.map_err(str::to_owned) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
