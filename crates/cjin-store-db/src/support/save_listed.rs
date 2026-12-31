use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LISTED_AGAIN};
use crate::reads::later_time::later_time;
use super::owner_words::owner_words;
use super::predicates::*;
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use cjin_store::Held;

impl Database {
    pub(super) fn save_listed(
        &self, call: &str, source: &str, key: &str, rows: &[Row], listed: &str, test_files: &[(String, String)],
    ) -> Result<(), String> {
        self.refuse_read_only(call)?;
        self.marked()?;
        let files = serde_json::to_string(test_files).map_err(|e| self.failure(call, e))?;
        let identity = keys(&["source", "key"]);
        self.publish(call, std::time::Instant::now(), || rows.to_vec(), |inputs| {
            inputs.link("inventory", source, key, rows)?;
            Ok(values(&[("source", source), ("key", key), ("tests", listed)], &[]))
        }, |store, mut inventory, unread| {
            let Some(time) = later_time(store, source, key, unread)? else { return Ok(None) };
            if !tests_readable(store, source, key, unread)? {
                return Ok(None);
            }
            inventory.insert("time".into(), TypedValue::Int(time));
            Ok(Some(inventory))
        }, |store, inventory, replaced| {
            store.delete("inventory_rows", &all_eq("inventory_rows", &[("source", source), ("key", key)])).map_err(Db::kit)?;
            store.upsert("inventory", inventory, &identity).map_err(Db::kit)?;
            if test_files.is_empty() {
                store.delete("inventory_files", &all_eq("inventory_files", &[("source", source), ("key", key)])).map_err(Db::kit)?;
            } else {
                let associations = values(&[("source", source), ("key", key), ("files", &files)], &[]);
                store.upsert("inventory_files", associations, &identity).map_err(Db::kit)?;
            }
            let mut unread = vec![];
            let swept = crate::pruning::sweep_sets::sweep_sets(store, replaced.clone(), &mut unread);
            self.meet(unread);
            swept?;
            Ok(Held { listings: vec![(source.into(), key.into())], ..Held::default() })
        }).map_err(|e| self.failure(call, e))
    }
}

fn tests_readable(store: &dyn RowStore, source: &str, key: &str, unread: &mut Vec<Unmet>) -> Result<bool, DbError> {
    let which = all_eq("inventory", &[("source", source), ("key", key)]);
    let rows = store.query_projected("inventory", &["tests"], Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(true) };
    let Err(reason) = row.text_in("tests", "tests") else { return Ok(true) };
    let identity = [source, key].map(|part| Some(TypedValue::Text(part.into()))).into();
    unread.push(unread_stored("inventory", identity, &owner_words("inventory", source), LISTED_AGAIN, &reason));
    Ok(false)
}
