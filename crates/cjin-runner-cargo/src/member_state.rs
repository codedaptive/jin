use std::collections::BTreeSet;

pub(super) fn member_state(evaluator: &dyn cjin_rows::RowSource, tracked: &BTreeSet<String>, name: &str) -> Option<String> {
    let path = evaluator.top().join(name);
    if evaluator.declared_outside(&path) {
        return None;
    }
    super::untracked_state::untracked_state(evaluator, tracked, &path, cjin_rows::WT).map(|row| row.hash)
}

#[cfg(test)]
#[path = "member_state_tests.rs"]
mod tests;
