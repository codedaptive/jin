use crate::declared_levels::declared_levels;
use crate::{declared_level, Declared, World};
use std::collections::BTreeMap;

pub(crate) fn current_declared(world: &World, states: &BTreeMap<String, String>) -> Result<BTreeMap<String, Declared>, String> {
    let mut current = BTreeMap::new();
    let mut missing = BTreeMap::new();
    for (file, state) in states {
        match std::fs::read(world.top.join(file)) {
            Ok(bytes) => { current.insert(file.clone(), declared_level(&bytes, &world.config.levels)); }
            Err(_) => { missing.insert(file.clone(), state.clone()); }
        }
    }
    if !missing.is_empty() {
        current.extend(declared_levels(world, &missing)?);
    }
    Ok(current)
}
