use super::Cargo;
use cjin_execution::{own_write_unchanged, OwnWrite};
use cjin_rows::{Row, STAT, WT};
use std::{collections::BTreeMap, time::SystemTime};

impl Cargo<'_> {
    pub(super) fn own_lock_rows(&self, rows: &[Row], started: SystemTime) -> Result<Vec<Row>, String> {
        let locks = self.own_locks.lock().unwrap_or_else(|e| e.into_inner()).clone();
        split(rows, &locks, started, &|name| {
            let mode = cjin_execution::read_written(&self.ctx.evaluator.top().join(name)).map(|written| written.mode);
            (self.ctx.evaluator.now(WT, name).hash, mode)
        })
    }
}

fn split(
    rows: &[Row], locks: &BTreeMap<String, OwnWrite>, started: SystemTime,
    now: &dyn Fn(&str) -> (String, Option<u32>),
) -> Result<Vec<Row>, String> {
    let mut rest = Vec::new();
    for row in rows {
        let same = locks.get(&row.name).filter(|_| matches!(row.kind.as_str(), WT | STAT)).and_then(|record| {
            let (hash, mode) = now(&row.name);
            own_write_unchanged(record, started, &hash, mode)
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
