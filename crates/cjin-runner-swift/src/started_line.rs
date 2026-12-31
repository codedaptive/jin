pub(crate) fn started_line(package: &str, base: Option<&str>, filled: Option<&str>, empty: bool) -> String {
    let start = format!("swift: the test build of {package}");
    let Some(base) = base else {
        return format!("{start} had no cache to start from: no base was given.");
    };
    match filled {
        Some(commit) => format!("{start} started from the cache of commit {commit}."),
        None if empty => format!("{start} had no cache to start from at base {base}."),
        None => format!("{start} started from this folder's own earlier build."),
    }
}

#[cfg(test)]
#[path = "started_line_tests.rs"]
mod tests;
