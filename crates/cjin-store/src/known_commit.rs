pub fn known_commit(commit: Option<&str>) -> Option<&str> {
    commit.filter(|commit| !commit.is_empty())
}

#[cfg(test)]
#[path = "known_commit_tests.rs"]
mod tests;
