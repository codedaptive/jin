use super::{predicates::*, Database};
use ccsrv_db::persistence_kit::{Column, OrderClause, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db};
use cjin_store::{Receipt, Receipts};

/// The schema version that stores each receipt's file and outside hashes (`receipt_states`).
const STATES: i32 = 4;

impl Receipts for Database {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        let id = receipt.id();
        let text = |json: serde_json::Result<String>| json.map_err(|e| e.to_string());
        let tests = text(serde_json::to_string(&receipt.tests))?;
        let children = text(serde_json::to_string(&receipt.children))?;
        let files = text(serde_json::to_string(&receipt.files))?;
        let outside = text(serde_json::to_string(&receipt.outside))?;
        self.0.write(|store| {
            if store.count("receipts", Some(&eq("receipts", "id", &id))).map_err(Db::kit)? != 0 {
                return Ok(id);
            }
            let scope = [("node", receipt.node.as_str()), ("level", &receipt.level), ("code", &receipt.code)];
            let order = [OrderClause::descending(Column::new("receipts", "sequence"))];
            let newest = store.query("receipts", Some(&all_eq("receipts", &scope)), &order, Some(1), None).map_err(Db::kit)?;
            let sequence = newest.first().map_or(1, |row| int_of(row, "sequence") + 1);
            let row = values(&[
                ("id", &id), scope[0], scope[1], scope[2], ("outcome", "pass"),
                ("tests", &tests), ("children", &children),
            ], &[("sequence", sequence)]);
            store.insert("receipts", row).map_err(Db::kit)?;
            let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
            let last = store.query("receipt_states", None, &order, Some(1), None).map_err(Db::kit)?;
            let sequence = last.first().map_or(1, |row| int_of(row, "sequence") + 1);
            let row = values(&[("id", &id), scope[0], scope[1], ("files", &files), ("outside", &outside)], &[("sequence", sequence)]);
            store.insert("receipt_states", row).map_err(Db::kit)?;
            Ok(id)
        }).map_err(|e| e.to_string())
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt(eq("receipts", "id", id))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt(all_eq("receipts", &[("node", node), ("level", level), ("code", code)]))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        if self.2 < STATES {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        let rows = self.0.read(|store| {
            store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| e.to_string())?;
        match rows.first() {
            Some(row) => self.receipt(&text_of(row, "id")),
            None => Ok(None),
        }
    }
}

impl Database {
    /// The newest receipt `which` selects, with its file and outside hashes; None when it has none stored (a receipt
    /// written before they were kept answers for nothing).
    fn read_receipt(&self, which: StoragePredicate) -> Result<Option<Receipt>, String> {
        if self.2 < STATES {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipts", "sequence"))];
        let rows = self.0.read(|store| {
            store.query("receipts", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| e.to_string())?;
        let Some(row) = rows.first() else { return Ok(None) };
        let id = text_of(row, "id");
        let states = self.0.read(|store| {
            store.query("receipt_states", Some(&eq("receipt_states", "id", &id)), &[], Some(1), None).map_err(Db::kit)
        }).map_err(|e| e.to_string())?;
        let Some(state) = states.first() else { return Ok(None) };
        let error = |e: serde_json::Error| e.to_string();
        Ok(Some(Receipt {
            node: text_of(row, "node"),
            level: text_of(row, "level"),
            code: text_of(row, "code"),
            tests: serde_json::from_str(&text_of(row, "tests")).map_err(error)?,
            children: serde_json::from_str(&text_of(row, "children")).map_err(error)?,
            files: serde_json::from_str(&text_of(state, "files")).map_err(error)?,
            outside: serde_json::from_str(&text_of(state, "outside")).map_err(error)?,
        }))
    }
}

