use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub fn is_output_under(tops: &[&Path], path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
    if created.is_empty() || !path.ancestors().any(|p| created.contains(p)) {
        return false;
    }
    if !created.contains(path) && path.components().any(|c| c == std::path::Component::ParentDir) {
        return false;
    }
    !tops.iter().any(|top| path.strip_prefix(top).is_ok_and(|p| tracked.contains(&p.to_string_lossy().replace('\\', "/"))))
}

#[cfg(test)]
#[path = "is_output_under_tests.rs"]
mod tests;
