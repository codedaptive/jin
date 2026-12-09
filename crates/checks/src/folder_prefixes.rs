//! Cuts a repository-relative path after each of its components.

/// The path cut after each of its components: `a`, `a/b`, `a/b/c` for `a/b/c`.
pub fn folder_prefixes(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(at, _)| &path[..at]).chain(std::iter::once(path))
}

#[cfg(test)]
#[path = "folder_prefixes_tests.rs"]
mod folder_prefixes_tests;
