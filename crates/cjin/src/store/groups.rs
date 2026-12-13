//! Stored groups of rows.

use super::predicates::{keys, values};
use crate::rows::Row;
use ccsrv_db::{text_of, Db};
use std::collections::HashMap;

/// Every stored group's members, by (name, hash).
pub fn all_groups(db: &Db) -> Result<HashMap<(String, String), Vec<Row>>, String> {
    db.read(|store| {
        let mut out: HashMap<(String, String), Vec<Row>> = HashMap::new();
        for row in store.query("groups", None, &[], None, None).map_err(Db::kit)? {
            let member = Row::new(&text_of(&row, "kind"), text_of(&row, "member"), text_of(&row, "member_hash"));
            out.entry((text_of(&row, "name"), text_of(&row, "hash"))).or_default().push(member);
        }
        Ok(out)
    })
    .map_err(|e| e.to_string())
}

/// Stores group (`name`, `hash`)'s members, inside the caller's transaction.
pub fn save_group(store: &dyn ccsrv_db::persistence_kit::RowStore, name: &str, hash: &str, members: &[Row]) -> Result<(), ccsrv_db::DbError> {
    for m in members {
        let fields = [("name", name), ("hash", hash), ("kind", m.kind.as_str()), ("member", m.name.as_str()), ("member_hash", m.hash.as_str())];
        store.upsert("groups", values(&fields, &[]), &keys(&["name", "hash", "kind", "member"])).map_err(Db::kit)?;
    }
    Ok(())
}
