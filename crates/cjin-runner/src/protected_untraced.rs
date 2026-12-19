pub fn protected_untraced<'a>(programs: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut names: Vec<_> = programs.into_iter().collect();
    if names.is_empty() {
        return None;
    }
    names.sort_unstable();
    names.dedup();
    Some(format!(
        "Programs the system protects from tracing ran untraced, as they are normally run: {}. \
         What they read while the tests ran was not observed; each test covers what it is built from.",
        names.join(", ")
    ))
}
