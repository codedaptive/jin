//! disputed_tests_text: the sentence that names the tests a dispute is about (spec s9).

/// `{names joined ", "} passed and failed on this code`, or `no test both passed and failed` when `tests` is empty.
pub fn disputed_tests_text(tests: &[String]) -> String {
    if tests.is_empty() {
        return "no test both passed and failed".to_string();
    }
    format!("{} passed and failed on this code", tests.join(", "))
}
