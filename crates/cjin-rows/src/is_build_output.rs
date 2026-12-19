use std::collections::BTreeSet;

pub fn is_build_output(rel: &str, tracked: &BTreeSet<String>) -> bool {
    if tracked.contains(rel) {
        return false;
    }
    let first = rel.split('/').next().unwrap_or("");
    [".git", ".jj", ".jin", "target"].contains(&first) || rel.contains("/target/")
        || rel.split('/').any(|part| part == ".build" || part == ".swiftpm")
}

#[cfg(test)]
#[path = "is_build_output_tests.rs"]
mod is_build_output_tests;
