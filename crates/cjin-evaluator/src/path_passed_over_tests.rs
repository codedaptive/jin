// codechi:test zut
use super::super::Evaluator;
use std::path::Path;

#[test]
fn path_passed_over_checks_each_ancestor_and_the_path() {
    let evaluator = Evaluator::new(Path::new("/nonexistent-jin-top"));
    let mut failures = Vec::new();
    for (rel, expected) in [
        ("pkg/__pycache__/x.pyc", true),
        ("__pycache__", true),
        ("src/lib.rs", false),
        ("pkg/.pytest_cache/v/cache", true),
    ] {
        let actual = evaluator.path_passed_over(rel);
        if actual != expected {
            failures.push((rel, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (path, expected, actual): {failures:?}");
}
