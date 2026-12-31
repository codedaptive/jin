pub fn tests_left(tests: &[String]) -> String {
    if tests.is_empty() {
        return "how many tests are left is not yet known".to_owned();
    }
    format!("tests left: {} ({})", tests.join(", "), tests.len())
}
