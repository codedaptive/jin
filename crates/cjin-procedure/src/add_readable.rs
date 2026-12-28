use crate::keys_judged::Histories;
use crate::read_observations::read_observations;
use cjin_store::Recorded;
use std::collections::hash_map::Entry;

pub(crate) fn add_readable(
    histories: &mut Histories, observations: &Histories, pair: (String, String),
    output: impl Fn(&str) -> Result<Option<String>, String>,
) {
    if let Entry::Vacant(slot) = histories.entry(pair) {
        let readable = read_observations(observations.get(slot.key()).map(Vec::as_slice)).into_iter()
            .filter(|row| output(&row.id).is_ok()).cloned().map(Recorded::Read).collect();
        slot.insert(readable);
    }
}
