use super::group_refs::GroupRefs;
use super::inputs::CHUNK;
use super::predicates::{all_eq, eq};
use super::prune::prune;
use super::prune_receipts::prune_receipts;
use super::sweep_blocks::sweep_blocks;
use super::sweep_groups::sweep_groups;
use super::sweep_history::sweep_history;
use super::sweep_programs::sweep_programs;
use super::sweep_row_hashes::sweep_row_hashes;
use super::sweep_rows::sweep_rows;
use super::tally::Tally;
use super::version_set::version_set;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{Live, Prune};
use std::collections::{BTreeMap, BTreeSet};

const CODES_PER_STEP: usize = 25;
type Step = Result<Option<Vec<String>>, DbError>;

#[derive(Default)]
pub(super) struct Walk {
    current: BTreeMap<String, i64>,
    folders: BTreeSet<String>,
    commits: BTreeSet<String>,
    groups: Option<GroupRefs>,
    pub(super) tally: Tally,
}

impl Walk {
    pub(super) fn new(live: &Live) -> Self {
        Self {
            folders: live.folders.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
            commits: live.commits.iter().cloned().collect(),
            ..Self::default()
        }
    }

    pub(super) fn prepare(&mut self, store: &dyn RowStore, request: &Prune) -> Result<(), DbError> {
        if self.current.is_empty() {
            for (runner, tools) in &request.versions {
                self.current.insert(runner.clone(), version_set(store, runner, tools)?);
            }
        }
        Ok(())
    }

    pub(super) fn advance(&mut self, store: &dyn RowStore, cursor: &[String]) -> Step {
        let (phase, after) = cursor.split_first().map_or(("", &[][..]), |(p, tail)| (p.as_str(), tail));
        let (tail, next) = match phase {
            "tests" | "tests-again" => return self.advance_test(store, after.first(), phase == "tests-again"),
            "blocks" => (sweep_blocks(store, after)?, "rows"),
            "rows" => (sweep_rows(store, after)?, "groups"),
            "groups" => (sweep_groups(store, after, &mut self.groups)?, "row_hashes"),
            "row_hashes" => (sweep_row_hashes(store, after)?, "programs"),
            "programs" => (sweep_programs(store, after)?, "history"),
            "history" => return sweep_history(store, after),
            _ => return self.advance_receipts(store, cursor),
        };
        Ok(Some(match tail {
            Some(mut more) => { more.insert(0, phase.into()); more }
            None => vec![next.into()],
        }))
    }

    fn advance_receipts(&mut self, store: &dyn RowStore, cursor: &[String]) -> Step {
        let after = match cursor {
            [phase, node, level] if phase == "receipts" => Some((node, level)),
            _ => None,
        };
        let Some((node, level)) = next_scope(store, after)? else { return Ok(Some(vec!["tests".into()])) };
        prune_receipts(store, &node, &level, &self.folders, &self.commits, &mut self.tally)?;
        Ok(Some(vec!["receipts".into(), node, level]))
    }

    fn advance_test(&mut self, store: &dyn RowStore, after: Option<&String>, again: bool) -> Step {
        let test = Column::new("registrations", "test");
        let which = after.map(|last| {
            let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
            compare(test.clone(), TypedValue::Text(last.clone()))
        });
        let order = [OrderClause::ascending(test)];
        let rows = store.query("registrations", which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
        let Some(row) = rows.first() else { return Ok(Some(vec!["blocks".into()])) };
        let name = text_of(row, "test");
        let deferred = prune(store, &name, &self.current, &self.folders, &self.commits, CODES_PER_STEP, &mut self.tally)?;
        let phase = if deferred { "tests-again" } else { "tests" };
        Ok(Some(vec![phase.into(), name]))
    }

    pub(super) fn sweep_keys<const N: usize>(
        store: &dyn RowStore, table: &str, columns: [&str; N], after: &[String],
        mut remove: impl FnMut([&str; N]) -> Result<bool, DbError>,
    ) -> Step {
        let order = columns.map(|name| OrderClause::ascending(Column::new(table, name)));
        let mut rows = Vec::new();
        for i in (0..N).rev() {
            let seek = (after.len() == N).then(|| {
                let mut terms: Vec<_> = (0..i).map(|j| eq(table, columns[j], &after[j])).collect();
                terms.push(StoragePredicate::Gt(Column::new(table, columns[i]), TypedValue::Text(after[i].clone())));
                StoragePredicate::And(terms)
            });
            rows.extend(store.query_projected(table, &columns, seek.as_ref(), &order, Some(CHUNK - rows.len()), None)
                .map_err(Db::kit)?);
            if seek.is_none() || rows.len() == CHUNK { break; }
        }
        let mut last = Vec::new();
        for row in &rows {
            let key = columns.map(|name| text_of(row, name));
            let fields = key.each_ref().map(String::as_str);
            if remove(fields)? {
                let pairs: Vec<_> = columns.into_iter().zip(fields).collect();
                store.delete(table, &all_eq(table, &pairs)).map_err(Db::kit)?;
            }
            last = key.into();
        }
        Ok((rows.len() == CHUNK).then_some(last))
    }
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
