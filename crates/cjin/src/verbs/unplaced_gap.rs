pub(crate) fn unplaced_gap(folder: &str, tests: &[(String, Option<String>)]) -> String {
    format!(
        "Tests of the test target {folder} belong to that target as a whole: {}. The build does not tell which one \
         of its files holds them, so there is no line to give for them. They run whenever any file the target is \
         built from changes.",
        cjin_zonemap::names(&tests.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>(), 10)
    )
}
