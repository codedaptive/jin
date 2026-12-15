use super::{predicates::*, Database};
use ccsrv_db::persistence_kit::{Column, OrderClause, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db};
use cjin_store::{Receipt, Receipts};

impl Receipts for Database {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        let id = receipt.id();
        let tests = serde_json::to_string(&receipt.tests).map_err(|e| e.to_string())?;
        let children = serde_json::to_string(&receipt.children).map_err(|e| e.to_string())?;
        self.0.write(|store| {
            if store.count("receipts", Some(&eq("receipts", "id", &id))).map_err(Db::kit)? != 0 {
                return Ok(id);
            }
            let scope = [("node", receipt.node.as_str()), ("level", &receipt.level), ("code", &receipt.code)];
            let order = [OrderClause::descending(Column::new("receipts", "sequence"))];
            let newest = store.query("receipts", Some(&all_eq("receipts", &scope)), &order, Some(1), None).map_err(Db::kit)?;
            let sequence = newest.first().map_or(1, |row| int_of(row, "sequence") + 1);
            let row = values(&[
                ("id", &id), scope[0], scope[1], scope[2], ("outcome", &receipt.outcome),
                ("tests", &tests), ("children", &children),
            ], &[("sequence", sequence)]);
            store.insert("receipts", row).map_err(Db::kit)?;
            Ok(id)
        }).map_err(|e| e.to_string())
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt(eq("receipts", "id", id))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt(all_eq("receipts", &[("node", node), ("level", level), ("code", code)]))
    }
}

impl Database {
    fn read_receipt(&self, which: StoragePredicate) -> Result<Option<Receipt>, String> {
        if self.2 < 3 {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipts", "sequence"))];
        let rows = self.0.read(|store| {
            store.query("receipts", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| e.to_string())?;
        let Some(row) = rows.first() else { return Ok(None) };
        Ok(Some(Receipt {
            node: text_of(row, "node"),
            level: text_of(row, "level"),
            code: text_of(row, "code"),
            outcome: text_of(row, "outcome"),
            tests: serde_json::from_str(&text_of(row, "tests")).map_err(|e| e.to_string())?,
            children: serde_json::from_str(&text_of(row, "children")).map_err(|e| e.to_string())?,
        }))
    }
}
