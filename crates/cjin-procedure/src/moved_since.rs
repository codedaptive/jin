use crate::outside_moved::outside_moved;
use cjin_repo::FileStates;
use cjin_rows::RowSource;
use cjin_store::Receipt;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn moved_since(
    receipt: Option<&Receipt>,
    now: &BTreeMap<String, String>,
    base: &FileStates,
    inside: &dyn Fn(&str) -> bool,
    keep: &dyn Fn(&str) -> bool,
    rows: &dyn RowSource,
) -> (Vec<String>, Vec<String>) {
    if let Some(receipt) = receipt {
        let outside = receipt.outside.iter()
            .filter(|(path, hash)| outside_moved(rows, path, hash))
            .map(|(path, _)| path.clone()).collect();
        return (receipt.changed(now), outside);
    }
    let mut files: BTreeSet<String> = now.iter()
        .filter(|(file, state)| base.0.get(*file) != Some(*state) && keep(file))
        .map(|(file, _)| file.clone()).collect();
    files.extend(base.0.keys().filter(|file| inside(file) && !now.contains_key(*file)).cloned());
    (files.into_iter().collect(), Vec::new())
}
