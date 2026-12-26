use std::collections::{BTreeSet, HashMap};

pub(crate) fn group_reasons(newest_first: impl IntoIterator<Item = (String, String)>) -> Vec<Vec<String>> {
    let mut places = HashMap::new();
    let mut groups: Vec<BTreeSet<String>> = Vec::new();
    for (id, reason) in newest_first {
        let place = *places.entry(id).or_insert(groups.len());
        if place == groups.len() {
            groups.push(BTreeSet::new());
        }
        groups[place].insert(reason);
    }
    groups.into_iter().map(|reasons| reasons.into_iter().collect()).collect()
}

#[cfg(test)]
#[path = "group_reasons_tests.rs"]
mod tests;
