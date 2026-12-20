use crate::{undeclared_test_file, Declared, Known};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn held_holder(
    holder: Option<String>, declared: &BTreeMap<String, String>, listed: impl Fn(&str) -> Known,
    own: &Declared, runs: &[(String, String)], held: &mut BTreeSet<String>,
) -> Option<String> {
    let holder = holder.filter(|file| declared.contains_key(file) || undeclared_test_file(file, declared, listed(file)));
    let keeps = matches!(own, Declared::Listed(word) if runs.iter().any(|(_, w)| w == word));
    held.extend(holder.iter().filter(|file| !keeps && !declared.contains_key(*file)).cloned());
    holder
}
