use super::declared_now::declared_now;
use super::init_listed::Unplaced;
use cjin_procedure::Declared;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn holder_levels(top: &Path, unplaced: &Unplaced, known: &BTreeSet<String>, levels: &[String])
    -> Result<(BTreeMap<String, Declared>, BTreeSet<String>), cjin_runner::RunFault> {
    let holders: BTreeSet<String> = unplaced.values().flatten().filter_map(|(_, holder)| holder.as_ref())
        .filter(|holder| !known.contains(*holder)).cloned().collect();
    declared_now(top, &holders, levels)
}
