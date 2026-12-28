use super::clear_doomed::clear_doomed;
use super::disputed::disputed;
use super::standing::standing;
use super::unmet::Unmet;
use super::write_caller_env::write_caller_env;
use super::{predicates::*, Database};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{refused_caller_env, CallerEnv, Held, Receipt};

impl Database {
    pub(super) fn save_receipt_rows(&self, receipt: &Receipt, env: Option<&CallerEnv>, config: Option<&str>) -> Result<String, String> {
        self.marked()?;
        if let Some(why) = env.and_then(refused_caller_env) {
            return Err(why);
        }
        let id = receipt.id();
        let text = |json: serde_json::Result<String>| json.map_err(|e| self.failure("save_receipt", e));
        let tests = text(serde_json::to_string(&receipt.tests))?;
        let children = text(serde_json::to_string(&receipt.children))?;
        let files = text(serde_json::to_string(&receipt.files))?;
        let outside = text(serde_json::to_string(&receipt.outside))?;
        let held = Held { receipts: vec![id.clone()], ..Held::default() };
        self.write_holding("save_receipt", Self::marked, |store, unread| {
            if let Some(why) = disputed(store, receipt, &self.8, unread)? {
                return Ok((Err(why), None));
            }
            clear_doomed(store, &id)?;
            if let Some(env) = env {
                write_caller_env(store, &id, env)?;
            }
            if let Some(digest) = config {
                store.upsert("receipt_caller_env", values(&[
                    ("receipt", &id), ("name", super::CONFIG_DIGEST), ("value", digest),
                ], &[]), &keys(&["receipt", "name"])).map_err(Db::kit)?;
            } else {
                store.delete("receipt_caller_env", &all_eq("receipt_caller_env", &[("receipt", &id), ("name", super::CONFIG_DIGEST)]))
                    .map_err(Db::kit)?;
            }
            let scope = [("node", receipt.node.as_str()), ("level", &receipt.level), ("code", &receipt.code)];
            let found = store.query("receipts", Some(&eq("receipts", "id", &id)), &[], Some(1), None).map_err(Db::kit)?;
            if let Some(row) = found.first() {
                let tests_held = decodes(&receipt.tests, serde_json::from_str(&text_of(row, "tests")));
                if !tests_held || !decodes(&receipt.children, serde_json::from_str(&text_of(row, "children"))) {
                    let held = values(&[("tests", &tests), ("children", &children)], &[]);
                    store.update("receipts", held, &eq("receipts", "id", &id)).map_err(Db::kit)?;
                }
                let states = store.query("receipt_states", Some(&eq("receipt_states", "id", &id)), &[], Some(1), None).map_err(Db::kit)?;
                if states.first().is_some_and(|state| super::decode_states::decode_states(state).is_none()) {
                    let held = values(&[("files", &files), ("outside", &outside)], &[]);
                    store.update("receipt_states", held, &eq("receipt_states", "id", &id)).map_err(Db::kit)?;
                }
                make_newest(store, &id, &scope, unread)?;
                return Ok((Ok(id.clone()), Some(held)));
            }
            let sequence = next_sequence(store, "receipts", Some(&all_eq("receipts", &scope)))?;
            let row = values(&[
                ("id", &id), scope[0], scope[1], scope[2], ("outcome", "pass"),
                ("tests", &tests), ("children", &children),
            ], &[("sequence", sequence)]);
            store.insert("receipts", row).map_err(Db::kit)?;
            let sequence = next_sequence(store, "receipt_states", None)?;
            let ints = [("sequence", sequence), ("complete", i64::from(receipt.complete))];
            let row = values(&[("id", &id), scope[0], scope[1], ("files", &files), ("outside", &outside)], &ints);
            store.insert("receipt_states", row).map_err(Db::kit)?;
            for test in &receipt.tests {
                store.upsert("receipt_tests", values(&[("test", &test.test), ("receipt", &id)], &[]), &keys(&["test", "receipt"]))
                    .map_err(Db::kit)?;
            }
            for child in &receipt.children {
                store.upsert("receipt_children", values(&[("child", child), ("receipt", &id)], &[]), &keys(&["child", "receipt"]))
                    .map_err(Db::kit)?;
            }
            Ok((Ok(id.clone()), Some(held)))
        }).map_err(|e| self.failure("save_receipt", e))?
    }
}

fn decodes<T>(_: &T, decoded: serde_json::Result<T>) -> bool {
    decoded.is_ok()
}

fn next_sequence(store: &dyn RowStore, table: &str, which: Option<&StoragePredicate>) -> Result<i64, DbError> {
    let order = [OrderClause::descending(Column::new(table, "sequence"))];
    let last = store.query(table, which, &order, Some(1), None).map_err(Db::kit)?;
    Ok(last.first().map_or(1, |row| int_of(row, "sequence") + 1))
}

fn make_newest(
    store: &dyn RowStore, id: &str, scope: &[(&str, &str); 3], unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let which = standing(store, "receipt_states", "id", all_eq("receipt_states", &scope[..2]), unread)?;
    let order = [OrderClause::descending(Column::new("receipt_states", "sequence"))];
    let newest = store.query("receipt_states", Some(&which), &order, Some(1), None).map_err(Db::kit)?;
    if newest.first().is_some_and(|row| text_of(row, "id") == id) {
        return Ok(());
    }
    let state = next_sequence(store, "receipt_states", None)?;
    store.update("receipt_states", values(&[], &[("sequence", state)]), &eq("receipt_states", "id", id)).map_err(Db::kit)?;
    let receipt = next_sequence(store, "receipts", Some(&all_eq("receipts", scope)))?;
    store.update("receipts", values(&[], &[("sequence", receipt)]), &eq("receipts", "id", id)).map_err(Db::kit)?;
    Ok(())
}
