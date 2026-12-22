use super::bounded_walk::bounded_walk;
use super::inputs::among_ints;
use super::predicates::{eq, keys, values};
use super::prune::prune;
use super::prune_listings::prune_listings;
use super::prune_receipts::prune_receipts;
use super::version_set::version_set;
use super::Database;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::Prune;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

const BUDGET: Duration = Duration::from_secs(2);
const BATCH_TIME: Duration = Duration::from_millis(250);
const BATCH: usize = 50;
const CODES_PER_STEP: usize = 25;

struct Walk {
    current: BTreeMap<String, i64>,
    folders: BTreeSet<String>,
    commits: BTreeSet<String>,
}

impl Database {
    pub(super) fn prune_walk(
        &self, request: &Prune, guard: fn(&Self) -> Result<(), String>,
    ) -> Result<(), String> {
        self.refuse_read_only("prune")?;
        guard(self)?;
        let Some(live) = &request.live else { return Ok(()) };
        let start = Instant::now();
        let mut walk = Walk {
            current: BTreeMap::new(),
            folders: live.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
            commits: live.commits.iter().cloned().collect(),
        };
        let mut versions = request.versions.iter();
        bounded_walk(BUDGET.min(self.deadline().limit()), BATCH_TIME, BATCH, || start.elapsed(), |run| {
            self.write_guarded("prune", guard, |store| {
                for (runner, tools) in versions.by_ref() {
                    walk.current.insert(runner.clone(), version_set(store, runner, tools)?);
                }
                let slot = among_ints("prune_cursor", "slot", &[1]);
                let rows = store.query("prune_cursor", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
                let mut cursor: Vec<String> = rows.first().and_then(|row| {
                    serde_json::from_str(&text_of(row, "cursor")).ok()
                }).unwrap_or_default();
                let done = run(&mut || {
                    let Some(next) = advance(store, &cursor, &walk)? else { return Ok(true) };
                    cursor = next;
                    Ok(false)
                })?;
                if done {
                    store.delete("prune_cursor", &slot).map_err(Db::kit)?;
                } else {
                    let text = serde_json::to_string(&cursor).map_err(|e| DbError::Backend(e.to_string()))?;
                    let row = values(&[("cursor", &text)], &[("slot", 1)]);
                    store.upsert("prune_cursor", row, &keys(&["slot"])).map_err(Db::kit)?;
                }
                Ok(done)
            })
        }).map(|_| ()).map_err(|e| self.failure("prune", e))
    }
}

fn advance(store: &dyn RowStore, cursor: &[String], walk: &Walk) -> Result<Option<Vec<String>>, DbError> {
    let after = match cursor {
        [phase, name] if phase == "tests" => return advance_test(store, walk, Some((name, false))),
        [phase, name] if phase == "tests-again" => return advance_test(store, walk, Some((name, true))),
        [phase, source] if phase == "listings" => return advance_listing(store, Some(source)),
        [phase, node, level] if phase == "receipts" => Some((node, level)),
        _ => None,
    };
    let Some((node, level)) = next_scope(store, after)? else { return advance_test(store, walk, None) };
    prune_receipts(store, &node, &level, &walk.folders, &walk.commits)?;
    Ok(Some(vec!["receipts".into(), node, level]))
}

fn advance_test(store: &dyn RowStore, walk: &Walk, after: Option<(&str, bool)>) -> Result<Option<Vec<String>>, DbError> {
    let test = Column::new("registrations", "test");
    let which = after.map(|(last, again)| {
        let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
        compare(test.clone(), TypedValue::Text(last.into()))
    });
    let order = [OrderClause::ascending(test)];
    let rows = store.query("registrations", which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return advance_listing(store, None) };
    let name = text_of(row, "test");
    let deferred = prune(store, &name, &walk.current, &walk.folders, &walk.commits, CODES_PER_STEP)?;
    let phase = if deferred { "tests-again" } else { "tests" };
    Ok(Some(vec![phase.into(), name]))
}

fn advance_listing(store: &dyn RowStore, after: Option<&str>) -> Result<Option<Vec<String>>, DbError> {
    let source = Column::new("inventory", "source");
    let which = after.map(|last| StoragePredicate::Gt(source.clone(), TypedValue::Text(last.into())));
    let order = [OrderClause::ascending(source)];
    let rows = store.query_projected("inventory", &["source"], which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(None) };
    let root = text_of(row, "source");
    prune_listings(store, &root)?;
    Ok(Some(vec!["listings".into(), root]))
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
