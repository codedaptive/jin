use super::{decode_states::decode_states, predicates::eq, Database, RECEIPTS};
use ccsrv_db::persistence_kit::{Column, OrderClause, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db};
use cjin_store::{Receipt, States};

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
        let Ok(tests) = serde_json::from_str(&text_of(row, "tests")) else { return Ok(None) };
        let Ok(children) = serde_json::from_str(&text_of(row, "children")) else { return Ok(None) };
        let Some(States { files, outside }) = decode_states(state) else { return Ok(None) };
        Ok(Some(Receipt {
            node: text_of(row, "node"),
            level: text_of(row, "level"),
            code: text_of(row, "code"),
            tests,
            children,
            files,
            outside,
            complete: self.1 >= super::INDEXED && int_of(state, "complete") == 1,
        }))
    }
}
