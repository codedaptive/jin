use super::{predicates::eq, Database, RECEIPTS};
use ccsrv_db::persistence_kit::{Column, OrderClause, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db};
use cjin_store::Receipt;

impl Database {
    pub(super) fn read_receipt(&self, call: &str, which: StoragePredicate) -> Result<Option<Receipt>, String> {
        self.check(call, std::time::Instant::now())?;
        if self.1 < RECEIPTS {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipts", "sequence"))];
        let rows = self.read(call, |store| {
            store.query("receipts", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| self.failure(call, e))?;
        let Some(row) = rows.first() else { return Ok(None) };
        let id = text_of(row, "id");
        let states = self.read(call, |store| {
            store.query("receipt_states", Some(&eq("receipt_states", "id", &id)), &[], Some(1), None).map_err(Db::kit)
        }).map_err(|e| self.failure(call, e))?;
        let Some(state) = states.first() else { return Ok(None) };
        let error = |e: serde_json::Error| self.failure(call, e);
        Ok(Some(Receipt {
            node: text_of(row, "node"),
            level: text_of(row, "level"),
            code: text_of(row, "code"),
            tests: serde_json::from_str(&text_of(row, "tests")).map_err(error)?,
            children: serde_json::from_str(&text_of(row, "children")).map_err(error)?,
            files: serde_json::from_str(&text_of(state, "files")).map_err(error)?,
            outside: serde_json::from_str(&text_of(state, "outside")).map_err(error)?,
            complete: self.1 >= super::INDEXED && int_of(state, "complete") == 1,
        }))
    }
}
