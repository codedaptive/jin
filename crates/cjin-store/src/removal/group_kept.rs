use crate::NamedBy;
use std::collections::HashSet;
use std::hash::Hash;

pub fn group_kept<N: Clone + Eq + Hash, E>(
    group: N,
    mut named_by: impl FnMut(&N) -> Result<NamedBy<N>, E>,
) -> Result<bool, E> {
    let mut visited = HashSet::from([group.clone()]);
    let mut pending = vec![group];
    while let Some(node) = pending.pop() {
        match named_by(&node)? {
            NamedBy::Root => return Ok(true),
            NamedBy::Groups(parents) => {
                pending.extend(parents.into_iter().filter(|parent| visited.insert(parent.clone())));
            }
        }
    }
    Ok(false)
}
