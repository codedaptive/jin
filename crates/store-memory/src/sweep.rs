use super::{group_keys::group_keys, Key, State};
use cjin_rows::{Row, GROUP};
use cjin_store::{group_kept, NamedBy};

pub(super) fn sweep(state: &mut State, mut groups: Vec<Key>) {
    while let Some(group) = groups.pop() {
        let Ok(kept) = group_kept(group.clone(), |key| Ok::<_, std::convert::Infallible>(named_by(state, key)));
        if kept {
            continue;
        }
        if let Some(members) = state.groups.remove(&group) {
            groups.extend(group_keys(&members));
        }
    }
}

fn named_by(state: &State, key: &Key) -> NamedBy<Key> {
    let reference = Row::new(GROUP, &key.0, &key.1);
    if state.rows.values().any(|rows| rows.contains(&reference))
        || state.inventories.values().any(|(_, inv)| inv.rows.contains(&reference))
    {
        return NamedBy::Root;
    }
    NamedBy::Groups(state.groups.iter()
        .filter(|(_, rows)| rows.contains(&reference))
        .map(|(parent, _)| parent.clone())
        .collect())
}
