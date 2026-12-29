use crate::reads::later_time::later_time;
use super::predicates::*;
use crate::Database;
use ccsrv_db::persistence_kit::TypedValue;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::Held;

impl Database {
    pub(super) fn save_listed(&self, call: &str, source: &str, key: &str, rows: &[Row], listed: &str) -> Result<(), String> {
        self.refuse_read_only(call)?;
        self.marked()?;
        let identity = keys(&["source", "key"]);
        self.publish(call, std::time::Instant::now(), || rows.to_vec(), |inputs| {
            inputs.link("inventory", source, key, rows)?;
            Ok(values(&[("source", source), ("key", key), ("tests", listed)], &[]))
        }, |store, mut inventory, replaced| {
            let mut unread = vec![];
            let time = later_time(store, Some(source), key, &mut unread)?;
            self.meet(unread);
            if let Some(time) = time {
                inventory.insert("time".into(), TypedValue::Int(time));
                store.delete("inventory_rows", &all_eq("inventory_rows", &[("source", source), ("key", key)])).map_err(Db::kit)?;
                store.upsert("inventory", inventory, &identity).map_err(Db::kit)?;
            }
            let mut unread = vec![];
            let swept = crate::pruning::sweep_sets::sweep_sets(store, replaced.clone(), &mut unread);
            self.meet(unread);
            swept?;
            Ok(Held { listings: vec![(source.into(), key.into())], ..Held::default() })
        }).map_err(|e| self.failure(call, e))
    }
}
