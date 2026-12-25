use super::init_listed::Unplaced;
use std::collections::BTreeSet;

pub(crate) fn needs_declaring(file: &str, unplaced: &Unplaced, holder_needs_line: &dyn Fn(&String) -> bool) -> bool {
    let Some(tests) = unplaced.get(file) else { return true };
    let holders: BTreeSet<&Option<String>> = tests.iter().map(|(_, holder)| holder).collect();
    match holders.into_iter().collect::<Vec<_>>().as_slice() {
        [Some(holder)] => holder_needs_line(holder),
        _ => true,
    }
}
