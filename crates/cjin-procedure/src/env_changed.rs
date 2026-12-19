use crate::scope::Changed;
use crate::World;
use cjin_rows::{session, ENV};
use std::collections::BTreeSet;

pub(crate) fn env_changed(world: &World, changed: &Changed) -> Result<Vec<(String, String)>, String> {
    let mut found = Vec::new();
    if world.config.caller_env.is_empty() {
        return Ok(found);
    }
    let error = |e: String| format!("4:{e}");
    let mut candidates = Vec::new();
    for name in &world.config.caller_env {
        for kind in [ENV, session::READ] {
            let now = world.rows.now(kind, name).hash;
            let all = world.store.built_from(kind, name, None).map_err(error)?;
            let current = world.store.built_from(kind, name, Some(&now)).map_err(error)?;
            candidates.extend(all.difference(&current).cloned().map(|pair| (pair, name)));
        }
    }
    if !candidates.is_empty() {
        let tests: BTreeSet<_> = candidates.iter().map(|((test, _), _)| test.clone()).collect();
        let latest = world.store.latest_keys(&tests.into_iter().collect::<Vec<_>>()).map_err(error)?;
        for ((test, key), name) in candidates {
            if latest.get(&test).and_then(|n| n.usable()) == Some(key.as_str()) {
                found.push((test, format!("caller_env {name} changed")));
            }
        }
    }
    let Some(receipt) = &changed.receipt else { return Ok(found) };
    let Some(env) = world.store.caller_env_of_receipt(&receipt.id()).map_err(error)? else { return Ok(found) };
    for name in world.config.caller_env.iter().filter(|name| !env.contains_key(*name)) {
        found.extend(receipt.tests.iter().map(|held| (held.test.clone(), format!("caller_env {name} was added"))));
    }
    Ok(found)
}
