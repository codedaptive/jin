use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn unreadable_read(
    evaluator: &dyn cjin_rows::RowSource, tracked: &BTreeSet<String>, path: &Path, kind: &str,
    built: &mut Vec<cjin_rows::Row>,
) -> bool {
    match super::untracked_state::untracked_state(evaluator, tracked, path, kind) {
        Some(row) if row.hash.starts_with(cjin_rows::UNREADABLE) => {
            built.push(row);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "unreadable_read_tests.rs"]
mod tests;
