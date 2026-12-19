use cjin_rows::ABSENT;
use cjin_store::Receipt;
use std::collections::BTreeMap;

pub(crate) fn left_by(receipt: &Receipt, now: &BTreeMap<String, String>) -> Vec<String> {
    receipt.files.iter()
        .filter(|(file, state)| *state == ABSENT && now.get(*file).is_some_and(|s| s != ABSENT))
        .map(|(file, _)| file.clone())
        .collect()
}
