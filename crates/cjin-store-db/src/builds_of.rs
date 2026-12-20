use super::inputs::{among_ints, CHUNK};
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
                builds.insert(*id, build(*id, &row));
            }
        }
    }
    Ok(builds)
}

fn build(id: i64, row: &StorageRow) -> Result<Option<String>, String> {
    let Some(TypedValue::Text(runner)) = row.get("runner") else {
        return Err(format!("version set {id}: runner is not text"));
    };
    let Some(TypedValue::Text(tools)) = row.get("tools") else {
        return Err(format!("version set {id}: tools is not text"));
    };
    let tools = serde_json::from_str::<Vec<(String, String)>>(tools)
        .map_err(|e| format!("version set {id}: unreadable tools: {e}"))?;
    if !runner.is_empty() {
        return Ok(None);
    }
    tools.into_iter().find(|(name, _)| name == "cjin")
        .map(|(_, build)| Some(build))
        .ok_or_else(|| format!("version set {id}: no cjin pair"))
}

#[cfg(test)]
#[path = "builds_of_tests.rs"]
mod tests;
