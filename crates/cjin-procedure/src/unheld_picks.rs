use crate::select::Selection;
use std::collections::BTreeSet;

pub(crate) fn unheld_picks(
    picked: &Selection, is_test: impl Fn(&str) -> bool, listed: impl Fn(&str) -> Result<Option<Vec<String>>, String>,
) -> Result<BTreeSet<String>, String> {
    let mut unheld: BTreeSet<_> = picked.ids.keys().filter(|id| !picked.held.contains_key(*id)).cloned().collect();
    for file in picked.files.keys().chain(picked.uncertain.keys()).filter(|f| is_test(f)) {
        if listed(file)?.is_none_or(|tests| tests.iter().any(|test| !picked.held.contains_key(test))) {
            unheld.insert(file.clone());
        }
    }
    Ok(unheld)
}
