use super::predicates::eq;
use super::prune::prune;
use super::prune_receipts::prune_receipts;
use super::{store_path, Database};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

const BUDGET: Duration = Duration::from_secs(2);
const BATCH_TIME: Duration = Duration::from_millis(250);
const BATCH: usize = 50;
const CODES_PER_STEP: usize = 25;

impl Database {
    pub(super) fn catch_up(&self, state: &Path, repository_id: &str) {
        if self.3.get().is_some() {
            return;
        }
        let start = Instant::now();
        let marker = store_path(state, repository_id).with_extension("bound");
        let saved = fs::read_to_string(&marker).unwrap_or_default();
        if saved == "done" {
            return;
        }
        let mut cursor: Vec<String> = serde_json::from_str(&saved).unwrap_or_default();
        while start.elapsed() < BUDGET {
            let Ok(done) = self.write("catch_up", |store| {
                let batch = Instant::now();
                for _ in 0..BATCH {
                    let Some(next) = advance(store, &cursor)? else { return Ok(true) };
                    cursor = next;
                    if batch.elapsed() >= BATCH_TIME {
                        break;
                    }
                }
                Ok(false)
            }) else { break };
            if done {
                let _ = fs::write(&marker, "done");
                break;
            }
            if let Ok(data) = serde_json::to_vec(&cursor) {
                let _ = fs::write(&marker, data);
            }
        }
    }
}

fn advance(store: &dyn RowStore, cursor: &[String]) -> Result<Option<Vec<String>>, DbError> {
    let after = match cursor {
        [phase, name] if phase == "tests" => return advance_test(store, Some((name, false))),
        [phase, name] if phase == "tests-again" => return advance_test(store, Some((name, true))),
        [phase, node, level] if phase == "receipts" => Some((node, level)),
        _ => None,
    };
    let Some((node, level)) = next_scope(store, after)? else { return advance_test(store, None) };
    prune_receipts(store, &node, &level)?;
    Ok(Some(vec!["receipts".into(), node, level]))
}

fn advance_test(store: &dyn RowStore, after: Option<(&str, bool)>) -> Result<Option<Vec<String>>, DbError> {
    let test = Column::new("registrations", "test");
    let which = after.map(|(last, again)| {
        let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
        compare(test.clone(), TypedValue::Text(last.into()))
    });
    let order = [OrderClause::ascending(test)];
    let rows = store.query("registrations", which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(None) };
    let name = text_of(row, "test");
    let held = super::held_results::held_results(store, &[&name])?;
    let deferred = prune(store, &held, &[], Some(CODES_PER_STEP), None)?;
    let phase = if deferred { "tests-again" } else { "tests" };
    Ok(Some(vec![phase.into(), name]))
}

fn next_scope(store: &dyn RowStore, after: Option<(&String, &String)>) -> Result<Option<(String, String)>, DbError> {
    let table = "receipt_states";
    let node = Column::new(table, "node");
    let level = Column::new(table, "level");
    let order = [OrderClause::ascending(node.clone()), OrderClause::ascending(level.clone())];
    let seek = |which: Option<&StoragePredicate>| {
        let rows = store.query(table, which, &order, Some(1), None).map_err(Db::kit)?;
        Ok(rows.first().map(|row| (text_of(row, "node"), text_of(row, "level"))))
    };
    let Some((name, last)) = after else { return seek(None) };
    let same = StoragePredicate::And(vec![
        eq(table, "node", name), StoragePredicate::Gt(level, TypedValue::Text(last.clone())),
    ]);
    if let Some(pair) = seek(Some(&same))? {
        return Ok(Some(pair));
    }
    seek(Some(&StoragePredicate::Gt(node, TypedValue::Text(name.clone()))))
}
