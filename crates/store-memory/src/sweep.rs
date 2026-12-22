use super::{group_keys::group_keys, Key, State};
use cjin_rows::{Row, GROUP};

pub(super) fn sweep(state: &mut State, mut groups: Vec<Key>) {
    while let Some(group) = groups.pop() {
        if live(state, &group) {
            continue;
        }
        if let Some(members) = state.groups.remove(&group) {
            groups.extend(group_keys(&members));
        }
    }
}

fn live(state: &State, group: &Key) -> bool {
    let reference = Row::new(GROUP, &group.0, &group.1);
    state.rows.values().any(|rows| rows.contains(&reference))
        || state.inventories.values().any(|(_, inv)| inv.rows.contains(&reference))
        || state.groups.iter().any(|(other, rows)| other != group && rows.contains(&reference))
}
