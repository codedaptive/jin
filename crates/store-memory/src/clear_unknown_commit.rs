use cjin_store::known_commit;

pub(crate) fn clear_unknown_commit(commit: &mut Option<String>) {
    if known_commit(commit.as_deref()).is_none() {
        *commit = None;
    }
}

#[cfg(test)]
#[path = "clear_unknown_commit_tests.rs"]
mod tests;
