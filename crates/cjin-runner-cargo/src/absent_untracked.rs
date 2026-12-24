use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn absent_untracked(
    evaluator: &dyn cjin_rows::RowSource, tracked: &BTreeSet<String>, path: &Path,
) -> bool {
    super::untracked_state::untracked_state(evaluator, tracked, path, cjin_rows::STAT).is_some_and(|row| row.hash == cjin_rows::ABSENT)
}

#[cfg(test)]
#[path = "absent_untracked_tests.rs"]
mod tests;
