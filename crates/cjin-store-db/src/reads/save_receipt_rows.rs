use super::clear_doomed::clear_doomed;
use super::disputed::disputed;
use super::list_cell::list_cell;
use super::newest_readable::newest_readable;
use super::next_sequence::next_sequence;
use super::normalize_caller_env::normalize_caller_env;
use super::receipt_of::receipt_of;
use super::standing::standing;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use super::write_caller_env::write_caller_env;
use crate::support::predicates::*;
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_store::{refused_caller_env, CallerEnv, Held, HeldTest, Receipt};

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
        self.write_holding("save_receipt", Self::marked, |store, unread| {
            if let Some(why) = disputed(store, receipt, &self.8, unread)? {
                return Ok((Err(why), None));
            }
            let scope = [("node", receipt.node.as_str()), ("level", &receipt.level), ("code", &receipt.code)];
            let metadata = eq("receipt_caller_env", "receipt", &id);
            let mut stored = store.query("receipt_caller_env", Some(&metadata), &[], None, None).map_err(Db::kit)?;
            normalize_caller_env(store, &mut stored, true, unread)?;
            if let Err(reason) = Self::read_receipt_metadata(stored) {
                let owner = StorageRow { values: values(&[("id", &id), scope[0], scope[1], scope[2]], &[]) };
                unread.push(unread_receipt(&owner, "id", &reason));
                return Ok((Ok(id.clone()), None));
            }
            let key = eq("receipts", "id", &id);
            let found = store.query("receipts", Some(&key), &[], Some(1), None).map_err(Db::kit)?;
            if let Some(row) = found.first() {
                let states = store.query("receipt_states", Some(&eq("receipt_states", "id", &id)), &[], Some(1), None).map_err(Db::kit)?;
                if let Some(reason) = damaged(row, states.first()) {
                    unread.push(unread_receipt(row, "id", &reason));
                    return Ok((Ok(id.clone()), None));
                }
            }
            clear_doomed(store, &id)?;
            write_metadata(store, &id, env, config)?;
            let held = Held { receipts: vec![id.clone()], ..Held::default() };
            if !found.is_empty() && store.count("receipts", Some(&key)).map_err(Db::kit)? > 0 {
                make_newest(store, &id, &scope, unread)?;
                return Ok((Ok(id.clone()), Some(held)));
            }
            let state_cells = [scope[0], scope[1], ("files", files.as_str()), ("outside", &outside)];
            let complete = i64::from(receipt.complete);
            let sequence = next_sequence(store, "receipts", Some(&all_eq("receipts", &scope)), unread)?;
            let row = values(&[
                ("id", &id), scope[0], scope[1], scope[2], ("outcome", "pass"),
                ("tests", &tests), ("children", &children),
            ], &[("sequence", sequence)]);
            store.insert("receipts", row).map_err(Db::kit)?;
            insert_states(store, &id, &state_cells, complete, unread)?;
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

fn write_metadata(store: &dyn RowStore, id: &str, env: Option<&CallerEnv>, config: Option<&str>) -> Result<(), DbError> {
    if let Some(env) = env {
        write_caller_env(store, id, env)?;
    }
    let key = [("receipt", id), ("name", crate::opening::schema_versions::CONFIG_DIGEST)];
    if let Some(digest) = config {
        let row = values(&[key[0], key[1], ("value", digest)], &[]);
        store.upsert("receipt_caller_env", row, &keys(&["receipt", "name"])).map_err(Db::kit)?;
    } else {
        store.delete("receipt_caller_env", &all_eq("receipt_caller_env", &key)).map_err(Db::kit)?;
    }
    Ok(())
}

fn damaged(row: &StorageRow, state: Option<&StorageRow>) -> Option<String> {
    let unreadable = |row: &StorageRow, columns: &[&str]| -> Vec<String> {
        columns.iter().filter_map(|column| row.text_in(column, column).err()).collect()
    };
    let mut reasons: Vec<_> = match state {
        Some(state) => receipt_of(row, state).err().into_iter()
            .chain(state.text_in("id", "file states").err())
            .chain(unreadable(state, &["node", "level"]))
            .chain(state.int_in("sequence", "sequence").err())
            .collect(),
        None => std::iter::once("it has no file states".to_owned())
            .chain(unreadable(row, &["node", "level", "code"]))
            .chain(list_cell::<Vec<HeldTest>>(row, "tests", "tests", |text| serde_json::from_str(text)).err())
            .chain(list_cell::<Vec<String>>(row, "children", "children", |text| serde_json::from_str(text)).err())
            .collect(),
    };
    reasons.extend(row.int_in("sequence", "sequence").err());
    reasons.dedup();
    (!reasons.is_empty()).then(|| reasons.join("; "))
}

fn insert_states(
    store: &dyn RowStore, id: &str, cells: &[(&str, &str); 4], complete: i64, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let sequence = next_sequence(store, "receipt_states", None, unread)?;
    let mut row = values(cells, &[("sequence", sequence), ("complete", complete)]);
    row.extend(values(&[("id", id)], &[]));
    store.insert("receipt_states", row).map_err(Db::kit)?;
    Ok(())
}

fn make_newest(
    store: &dyn RowStore, id: &str, scope: &[(&str, &str); 3], unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let which = standing(store, "receipt_states", "id", all_eq("receipt_states", &scope[..2]), unread)?;
    if let Some(row) = newest_readable(store, "receipt_states", Some(&which), unread)? {
        match row.text_in("id", "file states") {
            Ok(newest) if newest == id => return Ok(()),
            Ok(_) => {}
            Err(reason) => unread.push(unread_receipt(&row, "id", &reason)),
        }
    }
    let state = next_sequence(store, "receipt_states", None, unread)?;
    store.update("receipt_states", values(&[], &[("sequence", state)]), &eq("receipt_states", "id", id)).map_err(Db::kit)?;
    let receipt = next_sequence(store, "receipts", Some(&all_eq("receipts", scope)), unread)?;
    store.update("receipts", values(&[], &[("sequence", receipt)]), &eq("receipts", "id", id)).map_err(Db::kit)?;
    Ok(())
}
