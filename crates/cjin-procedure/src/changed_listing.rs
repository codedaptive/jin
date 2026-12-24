use crate::World;
use cjin_rows::{never_equal, LIST};
use std::collections::BTreeSet;

pub(crate) fn changed_listing(world: &World, folder: &str, read: &BTreeSet<(String, String)>, why: &str) -> Result<Vec<(String, String, String)>, String> {
    let now = world.rows.checked_now(LIST, folder);
    let current = if never_equal(&now) {
        BTreeSet::new()
    } else {
        world.store.built_from(LIST, folder, Some(&now)).map_err(|e| format!("4:{e}"))?
    };
    Ok(world.store.built_from(LIST, folder, None).map_err(|e| format!("4:{e}"))?.into_iter()
        .filter(|(test, key)| !current.contains(&(test.clone(), key.clone())) && !read.iter().any(|(t, _)| t == test))
        .map(|(test, key)| (test, key, why.to_string())).collect())
}
