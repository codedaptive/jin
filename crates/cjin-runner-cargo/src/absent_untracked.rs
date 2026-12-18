use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn absent_untracked(
    evaluator: &dyn cjin_rows::RowSource, tracked: &BTreeSet<String>, path: &Path,
) -> bool {
    let name = match path.strip_prefix(evaluator.top()) {
        Ok(relative) => {
            let name = relative.to_string_lossy().replace('\\', "/");
            if tracked.contains(&name) {
                return false;
            }
            name
        }
        Err(_) => path.to_string_lossy().into_owned(),
    };
    evaluator.now(cjin_rows::STAT, &name).hash == cjin_rows::ABSENT
}

#[cfg(test)]
#[path = "absent_untracked_tests.rs"]
mod tests;
