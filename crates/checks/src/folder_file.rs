//! `folder_file`: the repository-relative path of a name in a folder.

/// The path of `name` in the repository-relative `folder`: `name` itself when `folder` is `.` (the top), else
/// `folder/name`.
pub(crate) fn folder_file(folder: &str, name: &str) -> String {
    if folder == "." { name.to_owned() } else { format!("{folder}/{name}") }
}

#[cfg(test)]
#[path = "folder_file_tests.rs"]
mod folder_file_tests;
