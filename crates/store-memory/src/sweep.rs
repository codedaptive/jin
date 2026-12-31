use super::{group_keys::group_keys, Key, State};
use cjin_store::{group_kept, NamedBy};
use std::collections::{HashMap, HashSet};
use std::convert::Infallible;

pub(super) fn sweep(state: &mut State, mut groups: Vec<Key>) {
    if groups.is_empty() {
        return;
    }
    let mut rooted = HashSet::new();
    for rows in state.rows.values() {
        rooted.extend(group_keys(rows));
    }
    for (_, inventory) in state.inventories.values() {
        rooted.extend(group_keys(&inventory.rows));
    }
    let mut parents: HashMap<Key, Vec<Key>> = HashMap::new();
    for (parent, members) in &state.groups {
        for child in group_keys(members) {
            parents.entry(child).or_default().push(parent.clone());
        }
    }
    while let Some(group) = groups.pop() {
        let Ok(kept) = group_kept(group.clone(), |key| {
            Ok::<_, Infallible>(named_by(state, key, &rooted, &parents))
        });
        if kept {
            continue;
        }
        if let Some(members) = state.groups.remove(&group) {
            groups.extend(group_keys(&members));
        }
    }
}

fn named_by(
    state: &State,
    key: &Key,
    rooted: &HashSet<Key>,
    parents: &HashMap<Key, Vec<Key>>,
) -> NamedBy<Key> {
    if rooted.contains(key) {
        return NamedBy::Root;
    }
    NamedBy::Groups(
        parents.get(key).into_iter().flatten()
            .filter(|parent| state.groups.contains_key(*parent))
            .cloned()
            .collect(),
    )
}
