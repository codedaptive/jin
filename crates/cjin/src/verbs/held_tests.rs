use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn held_tests(file: &str, held: &BTreeMap<String, BTreeSet<String>>, unplaced: &super::init_listed::Unplaced)
    -> BTreeSet<String> {
    let mut ids = held.get(file).cloned().unwrap_or_default();
    ids.extend(unplaced.values().flatten().filter(|(_, holder)| holder.as_deref() == Some(file)).map(|(id, _)| id.clone()));
    ids
}
