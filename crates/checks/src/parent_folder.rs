//! `parent_folder`: the folder a repository path is in.

/// The repository-relative folder holding `path`: `.` for a path at the top, else the part before the last `/`.
pub(crate) fn parent_folder(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(parent, _)| parent)
}

#[cfg(test)]
#[path = "parent_folder_tests.rs"]
mod parent_folder_tests;
