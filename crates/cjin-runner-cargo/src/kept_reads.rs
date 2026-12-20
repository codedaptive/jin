use cjin_rows::{Row, WT};
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

#[path = "kept_reads_deref.rs"]
mod deref;

pub(super) struct KeptReads {
    rows: Vec<Row>,
    wt: OnceLock<HashSet<String>>,
    current: Mutex<Option<(u64, bool)>>,
}

impl KeptReads {
    pub(super) fn new(rows: Vec<Row>) -> Self {
        Self { rows, wt: OnceLock::new(), current: Mutex::new(None) }
    }

    pub(super) fn built_files(&self, epoch: u64, current: impl FnOnce(&[Row]) -> bool) -> Option<&HashSet<String>> {
        let mut cached = self.current.lock().unwrap_or_else(|e| e.into_inner());
        let ok = match *cached {
            Some((e, ok)) if e == epoch => ok,
            _ => {
                let ok = current(&self.rows);
                *cached = Some((epoch, ok));
                ok
            }
        };
        drop(cached);
        if !ok { return None; }
        Some(self.wt.get_or_init(|| {
            self.rows.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect()
        }))
    }
}

#[cfg(test)]
#[path = "kept_reads_tests.rs"]
mod tests;
