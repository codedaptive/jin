use std::collections::BTreeSet;

pub(crate) fn has_tracked(path: &str, tracked: &BTreeSet<String>) -> bool {
    let prefix = format!("{path}/");
    tracked.contains(path) || tracked.range(prefix.clone()..).next().is_some_and(|file| file.starts_with(&prefix))
}

#[cfg(test)]
#[path = "has_tracked_tests.rs"]
mod has_tracked_tests;
