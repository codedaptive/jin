use std::collections::BTreeSet;

pub(crate) fn dependents_ending(tests: &BTreeSet<String>) -> String {
    if tests.is_empty() {
        return "; no test Jin knows depends on it.".to_string();
    }
    format!("; the tests that depend on it: {}.", tests.iter().map(String::as_str).collect::<Vec<_>>().join(", "))
}
