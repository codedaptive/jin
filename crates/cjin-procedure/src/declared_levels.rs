use crate::declared_level::declared_level;
use crate::split::split;
use crate::{Declared, World};
use std::collections::BTreeMap;

pub(crate) fn declared_levels(world: &World, states: &BTreeMap<String, String>) -> Result<BTreeMap<String, Declared>, String> {
    let ids: Vec<String> = states.values().map(|state| split(state).0.to_string()).filter(|id| !id.is_empty()).collect();
    let blobs = world.repo.blobs(world.top, &ids).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    Ok(states.iter().map(|(file, state)| {
        let level = blobs.get(split(state).0).map_or(Declared::Undeclared, |bytes| declared_level(bytes, &world.config.levels));
        (file.clone(), level)
    }).collect())
}
