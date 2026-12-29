use super::set_build::set_build;
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::{BTreeSet, HashMap};

pub(super) fn builds_of(
    store: &dyn RowStore,
    ids: &BTreeSet<i64>,
) -> Result<HashMap<i64, Result<Option<String>, String>>, DbError> {
    let mut builds = HashMap::new();
    for chunk in ids.iter().copied().collect::<Vec<_>>().chunks(CHUNK) {
        let which = among_ints("version_sets", "id", chunk);
        for row in store.query("version_sets", Some(&which), &[], None, None).map_err(Db::kit)? {
            if let Some(TypedValue::Int(id)) = row.get("id") {
                builds.insert(*id, build(&row));
            }
        }
    }
    Ok(builds)
}

fn build(row: &StorageRow) -> Result<Option<String>, String> {
    let Some(TypedValue::Text(runner)) = row.get("runner") else {
        return Err("unreadable runner".into());
    };
    let Some(TypedValue::Text(tools)) = row.get("tools") else {
        return Err("unreadable tools".into());
    };
    let tools = serde_json::from_str::<Vec<(String, String)>>(tools)
        .map_err(|_| "unreadable tools")?;
    Ok(set_build(runner, &tools))
}

#[cfg(test)]
#[path = "builds_of_tests.rs"]
mod tests;
