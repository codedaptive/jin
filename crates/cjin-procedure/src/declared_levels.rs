use crate::header_declaration::header_declaration;
use crate::split::split;
use crate::World;
use std::collections::BTreeMap;

pub(crate) fn declared_levels(world: &World, states: &BTreeMap<String, String>) -> Result<BTreeMap<String, Option<String>>, String> {
    let ids: Vec<String> = states.values().map(|state| split(state).0.to_string()).filter(|id| !id.is_empty()).collect();
    let blobs = world.repo.blobs(world.top, &ids).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    Ok(states.iter().map(|(file, state)| {
        let level = blobs.get(split(state).0).and_then(|bytes| {
            let (start, end) = header_declaration(bytes)?;
            let line = std::str::from_utf8(&bytes[start..end]).ok()?;
            line.split_whitespace().skip_while(|w| !w.ends_with("codechi:test")).nth(1).map(str::to_string)
        });
        (file.clone(), level)
    }).collect())
}
