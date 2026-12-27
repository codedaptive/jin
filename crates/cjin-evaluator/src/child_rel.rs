pub(super) fn child_rel(dir: &str, name: &str) -> String {
    match dir.trim_end_matches('/') {
        "" | "." => name.to_owned(),
        dir => format!("{dir}/{name}"),
    }
}

#[cfg(test)]
#[path = "child_rel_tests.rs"]
mod child_rel_tests;
