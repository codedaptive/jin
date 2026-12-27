use std::collections::BTreeMap;

pub fn changed_files(then: &BTreeMap<String, String>, now: &BTreeMap<String, String>) -> Vec<String> {
    let mut changed: Vec<String> = now.iter()
        .filter(|(path, state)| then.get(*path) != Some(*state) || crate::never_equal(state))
        .map(|(path, _)| path.clone()).collect();
    changed.extend(then.keys().filter(|path| !now.contains_key(*path)).cloned());
    changed.sort_unstable();
    changed
}

#[cfg(test)]
#[path = "changed_files_tests.rs"]
mod changed_files_tests;
