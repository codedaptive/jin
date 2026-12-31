use std::{collections::BTreeSet, path::Path};

pub(super) fn lock_tracked(top: &Path, tracked: &BTreeSet<String>, workspace: &Path) -> bool {
    workspace.strip_prefix(top).is_ok_and(|root| {
        tracked.contains(&cjin_cases::normal_path(&root.join("Cargo.lock").to_string_lossy()))
    })
}

#[cfg(test)]
#[path = "lock_tracked_tests.rs"]
mod tests;
