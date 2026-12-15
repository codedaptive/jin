use super::{predicates::*, Database};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{Receipt, Receipts, States, REFUSED_RECEIPT};
use std::collections::BTreeSet;

use super::RECEIPTS;

impl Receipts for Database {
    /// Saves `receipt` in one transaction with what it stands on: refused (Err starting with `REFUSED_RECEIPT`) when
    /// a result it holds is disputed by a failure or error recorded under the same registration, or a receipt below
    /// it no longer exists.
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        let id = receipt.id();
        let text = |json: serde_json::Result<String>| json.map_err(|e| e.to_string());
        let tests = text(serde_json::to_string(&receipt.tests))?;
        let children = text(serde_json::to_string(&receipt.children))?;
        let files = text(serde_json::to_string(&receipt.files))?;
        let outside = text(serde_json::to_string(&receipt.outside))?;
        let indexed = self.1 >= super::INDEXED;
        let saved = self.0.write(|store| {
            if let Some(why) = disputed(store, receipt)? {
                return Ok(Err(why));
            }
            if store.count("receipts", Some(&eq("receipts", "id", &id))).map_err(Db::kit)? != 0 {
                return Ok(Ok(id.clone()));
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
            let mut ints = vec![("sequence", sequence)];
            if indexed {
                ints.push(("complete", i64::from(receipt.complete)));
            }
            let row = values(&[("id", &id), scope[0], scope[1], ("files", &files), ("outside", &outside)], &ints);
            store.insert("receipt_states", row).map_err(Db::kit)?;
            if indexed {
                for test in &receipt.tests {
                    store.upsert("receipt_tests", values(&[("test", &test.test), ("receipt", &id)], &[]), &keys(&["test", "receipt"]))
                        .map_err(Db::kit)?;
                }
                for child in &receipt.children {
                    store.upsert("receipt_children", values(&[("child", child), ("receipt", &id)], &[]), &keys(&["child", "receipt"]))
                        .map_err(Db::kit)?;
                }
            }
            Ok(Ok(id.clone()))
        }).map_err(|e| e.to_string())?;
        saved
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt(eq("receipts", "id", id))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.read_receipt(all_eq("receipts", &[("node", node), ("level", level), ("code", code)]))
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        if self.1 < RECEIPTS {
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

    fn latest_states(&self, node: &str, level: &str) -> Result<Option<States>, String> {
        if self.1 < RECEIPTS {
            return Ok(None);
        }
        let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
        let which = all_eq("receipt_states", &[("node", node), ("level", level)]);
        let rows = self.0.read(|store| {
            store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)
        }).map_err(|e| e.to_string())?;
        let Some(row) = rows.first() else { return Ok(None) };
        let error = |e: serde_json::Error| e.to_string();
        Ok(Some(States {
            files: serde_json::from_str(&text_of(row, "files")).map_err(error)?,
            outside: serde_json::from_str(&text_of(row, "outside")).map_err(error)?,
        }))
    }
}

/// Why `receipt` cannot be saved, or None: a result it holds has a failure or an error recorded beside it under the
/// same registration and not forgotten, or a receipt below it is gone.
fn disputed(store: &dyn RowStore, receipt: &Receipt) -> Result<Option<String>, DbError> {
    for held in &receipt.tests {
        let found = store.query("observations", Some(&eq("observations", "id", &held.result)), &[], Some(1), None).map_err(Db::kit)?;
        let Some(result) = found.first() else { continue };
        let same = all_eq("observations", &[("test", &held.test), ("key", &text_of(result, "key"))]);
        let beside = store.query("observations", Some(&same), &[], None, None).map_err(Db::kit)?;
        if beside.iter().any(|o| int_of(o, "forgotten") == 0 && text_of(o, "outcome") != "pass") {
            return Ok(Some(format!("{REFUSED_RECEIPT}{} is disputed: a run of the same code did not pass.", held.test)));
        }
    }
    for child in &receipt.children {
        if store.count("receipts", Some(&eq("receipts", "id", child))).map_err(Db::kit)? == 0 {
            return Ok(Some(format!("{REFUSED_RECEIPT}the receipt below it, {}, no longer holds.", &child[..child.len().min(12)])));
        }
    }
    Ok(None)
}

/// Removes every receipt holding a result of one of `tests`, and every receipt that relied on a removed one, up to the
/// top, inside the caller's transaction.
pub(super) fn remove_standing_on(store: &dyn RowStore, tests: &[&str]) -> Result<(), DbError> {
    let mut doomed = BTreeSet::new();
    let mut next = Vec::new();
    for test in tests {
        for row in store.query("receipt_tests", Some(&eq("receipt_tests", "test", test)), &[], None, None).map_err(Db::kit)? {
            next.push(text_of(&row, "receipt"));
        }
    }
    while let Some(id) = next.pop() {
        if !doomed.insert(id.clone()) {
            continue;
        }
        for row in store.query("receipt_children", Some(&eq("receipt_children", "child", &id)), &[], None, None).map_err(Db::kit)? {
            next.push(text_of(&row, "receipt"));
        }
    }
    for id in &doomed {
        store.delete("receipts", &eq("receipts", "id", id)).map_err(Db::kit)?;
        store.delete("receipt_states", &eq("receipt_states", "id", id)).map_err(Db::kit)?;
        store.delete("receipt_tests", &eq("receipt_tests", "receipt", id)).map_err(Db::kit)?;
        store.delete("receipt_children", &eq("receipt_children", "receipt", id)).map_err(Db::kit)?;
    }
    Ok(())
}

impl Database {
    /// The newest receipt `which` selects, with its file and outside hashes and what it stands for; None when it has
    /// none stored, or the database is older than this schema (ruling 41: its receipts answer for nothing).
    fn read_receipt(&self, which: StoragePredicate) -> Result<Option<Receipt>, String> {
        if self.1 < RECEIPTS {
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
            complete: self.1 >= super::INDEXED && int_of(state, "complete") == 1,
        }))
    }
}
