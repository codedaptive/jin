//! `parse_name_status`: `git diff --name-status -z` output as changed paths.

use super::{ChangeKind, ChangedPath};

/// NUL-separated pairs of status and path: `A` is Added, `D` Deleted, any other status Changed. An empty status
/// token (the end of the output) ends the list; paths are kept as git prints them.
pub(crate) fn parse_name_status(output: &str) -> Vec<ChangedPath> {
    let mut changes = Vec::new();
    let mut tokens = output.split('\0');
    while let (Some(status), Some(path)) = (tokens.next().filter(|s| !s.is_empty()), tokens.next()) {
        let kind = match status {
            "A" => ChangeKind::Added,
            "D" => ChangeKind::Deleted,
            _ => ChangeKind::Changed,
        };
        changes.push(ChangedPath { path: path.to_string(), kind });
    }
    changes
}
