pub(crate) fn unplaced_gap(folder: &str, tests: &[(String, Option<String>)]) -> String {
    format!(
        "{} tests of the test target {folder} belong to that target as a whole (the first: {}): the build does not tell \
         which one of its files holds them, so there is no line to give for them. They run whenever any file the target \
         is built from changes.",
        tests.len(), tests.first().map(|(id, _)| id.as_str()).unwrap_or_default()
    )
}
