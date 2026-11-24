//! `parse_changes_status`: `git diff --name-status --find-renames -z` output as changed paths.

use super::{ChangeKind, ChangedPath};

/// NUL-separated fields, empty ones dropped: a rename (`R…`) or copy (`C…`) spends three (status, old path, new
/// path) and is Renamed from the old path; anything else spends two, `A…` Added, `D…` Deleted, any other status
/// Changed. A status with its path missing ends the list. The fork's `parseNameStatus` (4fdda779
/// src/extensions/queries/blast/diff.ts:255-275); walking fields, not lines, keeps a rename's old path from being
/// paired with the next status.
pub(crate) fn parse_changes_status(output: &str) -> Vec<ChangedPath> {
    let mut fields = output.split('\0').filter(|f| !f.is_empty());
    let mut changes = Vec::new();
    while let Some(status) = fields.next() {
        let kind = if status.starts_with('R') || status.starts_with('C') {
            match fields.next() {
                Some(from) => ChangeKind::Renamed { from: from.to_string() },
                None => break,
            }
        } else if status.starts_with('A') {
            ChangeKind::Added
        } else if status.starts_with('D') {
            ChangeKind::Deleted
        } else {
            ChangeKind::Changed
        };
        let Some(path) = fields.next() else { break };
        changes.push(ChangedPath { path: path.to_string(), kind });
    }
    changes
}
