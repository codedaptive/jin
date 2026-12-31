use super::{predicates::all_eq, Database, CALLER_ENV, RECEIPTS};
use ccsrv_db::persistence_kit::{Column, OrderClause};
use ccsrv_db::{text_of, Db};
use std::collections::HashSet;

impl Database {
    pub(super) fn read_receipt_commits(&self, node: &str, level: &str) -> Result<Vec<(String, Option<String>)>, String> {
        let call = "receipt_commits_of";
        self.check(call, std::time::Instant::now())?;
        if self.1 < RECEIPTS {
            return Ok(Vec::new());
        }
        self.read(call, |store| {
            let scoped = |table: &str, columns: &[&str]| {
                let which = all_eq(table, &[("node", node), ("level", level)]);
                let order = [OrderClause::descending(Column::new(table, "sequence"))];
                store.query_projected(table, columns, Some(&which), &order, None, None).map_err(Db::kit)
            };
            let mut result = Vec::new();
            let mut committed = HashSet::new();
            let receipts: HashSet<_> = scoped("receipts", &["id"])?
                .iter().map(|row| text_of(row, "id")).collect();
            let commits = if self.1 >= CALLER_ENV { scoped("receipt_commits", &["receipt", "commit_id"])? } else { Vec::new() };
            for row in commits {
                let id = text_of(&row, "receipt");
                if !receipts.contains(&id) {
                    continue;
                }
                committed.insert(id.clone());
                result.push((id, Some(text_of(&row, "commit_id"))));
            }
            for row in scoped("receipt_states", &["id"])? {
                let id = text_of(&row, "id");
                if !committed.contains(&id) {
                    result.push((id, None));
                }
            }
            Ok(result)
        }).map_err(|e| self.failure(call, e))
    }
}
