use crate::World;
use std::collections::BTreeSet;

pub(crate) fn stored_ignored(world: &World) -> Result<BTreeSet<String>, String> {
    let mut ignored = BTreeSet::new();
    for runner in &world.config.runners {
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            match cjin_discovery::matching_inventory(world.store, &source, &|row| world.rows.current(row), &|name| world.rows.tracked(name))? {
                Some(inventory) => ignored.extend(inventory.ignored),
                None => ignored.extend(world.store.inventories_of(&source)?.into_iter().flat_map(|inv| inv.ignored)),
            }
        }
    }
    Ok(ignored)
}
