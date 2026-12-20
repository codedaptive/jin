use cjin_repo::FileStates;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn partial_changed(
    receipt_files: Vec<String>,
    now: &BTreeMap<String, String>,
    base: &FileStates,
    declared_only: &BTreeMap<String, bool>,
    inside: impl Fn(&str) -> bool,
) -> BTreeSet<String> {
    let mut files: BTreeSet<_> = receipt_files.into_iter().collect();
    files.extend(now.iter()
        .filter(|(file, state)| base.0.get(*file) != Some(*state) && declared_only.get(*file) != Some(&false))
        .map(|(file, _)| file.clone()));
    files.extend(base.0.keys().filter(|file| inside(file) && !now.contains_key(*file)).cloned());
    files
}
