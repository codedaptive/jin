use super::inputs::{among_ints, CHUNK};
use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use std::collections::{BTreeSet, HashMap};

pub(super) fn builds_of(store: &dyn RowStore, ids: &BTreeSet<i64>) -> Result<HashMap<i64, String>, DbError> {
    let mut builds = HashMap::new();
    for chunk in ids.iter().copied().collect::<Vec<_>>().chunks(CHUNK) {
        let which = StoragePredicate::And(vec![
            among_ints("version_sets", "id", chunk),
            eq("version_sets", "runner", ""),
        ]);
        for row in store.query("version_sets", Some(&which), &[], None, None).map_err(Db::kit)? {
            let Ok(tools) = serde_json::from_str::<Vec<(String, String)>>(&text_of(&row, "tools")) else {
                continue;
            };
            if let Some((_, build)) = tools.into_iter().find(|(name, _)| name == "cjin") {
                builds.insert(int_of(&row, "id"), build);
            }
        }
    }
    Ok(builds)
}
