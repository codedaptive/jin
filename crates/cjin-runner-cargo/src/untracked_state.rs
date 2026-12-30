use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn untracked_state(
    evaluator: &dyn cjin_rows::RowSource, tracked: &BTreeSet<String>, path: &Path, kind: &str,
) -> Option<cjin_rows::Row> {
    let name = match path.strip_prefix(evaluator.top()) {
        Ok(relative) => {
            let name = relative.to_string_lossy().replace('\\', "/");
            if tracked.contains(&name) {
                return None;
            }
            name
        }
        Err(_) => path.to_string_lossy().into_owned(),
    };
    Some(evaluator.now(kind, cjin_rows::written_name(&name)))
}

#[cfg(test)]
#[path = "untracked_state_tests.rs"]
mod tests;
