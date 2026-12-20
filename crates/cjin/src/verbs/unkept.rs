use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use std::collections::BTreeSet;

pub(super) fn unkept(
    stored: &[(String, String, String)],
    placed: &BTreeSet<String>,
    kept: &BTreeSet<(String, String)>,
) -> Vec<NotKnown> {
    let mut seen: BTreeSet<_> = kept.iter().map(|(file, _)| file).collect();
    let unplaced: BTreeSet<_> = stored.iter().filter_map(|(file, test, _)| {
        (!placed.contains(test)).then_some(file)
    }).collect();
    stored.iter().filter(|(file, _, _)| seen.insert(file)).map(|(file, _, _)| NotKnown {
        path: file.clone(),
        reason: if unplaced.contains(file) { Reason::Unplaced } else { Reason::Level },
    }).collect()
}
