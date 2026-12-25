use crate::is_left_out;
use std::collections::BTreeSet;

pub fn not_left_out(names: &[String], left_out: &BTreeSet<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    names.iter()
        .filter(|name| !is_left_out(name, left_out) && seen.insert(*name))
        .cloned()
        .collect()
}
