use super::Cargo;
use cjin_execution::{own_write_unchanged, read_written, OwnWrite, Written};
use cjin_rows::{Row, STAT, WT};
use std::collections::BTreeMap;

impl Cargo<'_> {
    pub(super) fn own_lock_rows(&self, rows: &[Row]) -> Result<Vec<Row>, String> {
        let locks = self.own_locks.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let evaluator = self.ctx.evaluator;
        split(rows, &locks, &|name| {
            (evaluator.now(WT, name).hash, read_written(&evaluator.top().join(name)))
        })
    }
}

fn split(
    rows: &[Row], locks: &BTreeMap<String, OwnWrite>, now: &dyn Fn(&str) -> (String, Option<Written>),
) -> Result<Vec<Row>, String> {
    let mut rest = Vec::new();
    for row in rows {
        let same = locks.get(&row.name).filter(|_| matches!(row.kind.as_str(), WT | STAT)).and_then(|record| {
            let (hash, written) = now(&row.name);
            own_write_unchanged(record, written, &hash)
        });
        match same {
            Some(true) => {}
            Some(false) => return Err(row.name.clone()),
            None => rest.push(row.clone()),
        }
    }
    Ok(rest)
}

#[cfg(test)]
#[path = "own_lock_rows_tests.rs"]
mod tests;
