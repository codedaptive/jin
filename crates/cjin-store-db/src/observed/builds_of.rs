use super::decode_version_set::decode_version_set;
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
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
                let (runner, build) = decode_version_set(&row);
                builds.insert(*id, runner.and(build));
            }
        }
    }
    Ok(builds)
}

#[cfg(test)]
#[path = "builds_of_tests.rs"]
mod tests;
