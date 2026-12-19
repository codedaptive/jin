use crate::World;
use cjin_discovery::{kept_failure, matching_inventory};
use cjin_rows::Row;

pub(crate) fn unknown_root(world: &World, id: &str, source: &str) -> Result<Option<(String, bool)>, String> {
    let current = |row: &Row| world.rows.current(row);
    let tracked = |name: &str| world.rows.tracked(name);
    if matching_inventory(world.store, source, &current, &tracked)?.is_some() {
        return Ok(None);
    }
    if let Some(message) = kept_failure(world.store, source, &current, &tracked)? {
        let message = message.trim_start_matches("3:");
        return Ok(Some((format!("{id}: the tests of {source} cannot be known: its listing failed: {message}"), true)));
    }
    Ok(Some((format!("{id}: the tests of {source} are not known: no listing is kept for this code."), false)))
}
