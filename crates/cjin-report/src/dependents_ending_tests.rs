// codechi:test zut
use super::dependents_ending::dependents_ending;
use std::collections::BTreeSet;

#[test]
fn dependents_ending_names_the_tests_or_none() {
    let mut failed = Vec::new();
    for (label, ids, expected) in [
        ("no tests", vec![], "; no test Jin knows depends on it."),
        ("one test", vec!["py:a::t"], "; the tests that depend on it: py:a::t."),
        ("two tests sorted", vec!["py:z::t", "py:a::t"], "; the tests that depend on it: py:a::t, py:z::t."),
    ] {
        let tests: BTreeSet<String> = ids.iter().map(|id: &&str| (*id).to_string()).collect();
        if dependents_ending(&tests) != expected {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
