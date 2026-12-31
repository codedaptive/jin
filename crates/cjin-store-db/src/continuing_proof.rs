use super::Database;
use ccsrv_db::persistence_kit::{Column, OrderClause};
use ccsrv_db::{int_of, text_of, Db};

impl Database {
    pub fn continuing_proof(&self) -> Result<bool, String> {
        let order = [OrderClause::descending(Column::new("invocations", "id"))];
        self.read("continuing_proof", |store| {
                let calls = store.query("invocations", None, &order, Some(1), None).map_err(Db::kit)?;
                let latest = calls.first();
                Ok(latest.is_some_and(|r| {
                    text_of(r, "kind") == "prove"
                        && int_of(r, "refused") == 0
                        && int_of(r, "picked") > int_of(r, "answered") + int_of(r, "ran")
                }))
            })
            .map_err(|e| self.failure("continuing_proof", e))
    }
}
