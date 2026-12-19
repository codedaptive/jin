use super::{out_state::out_state, rows_from_reads::canonical, walk::walk, Evaluator};
use cjin_rows::{Row, OUT};
use std::collections::BTreeSet;

impl Evaluator {
    pub(super) fn snapshot(&self) -> Vec<Row> {
        let entries: BTreeSet<_> = self.outside.iter()
            .map(|entry| entry.canonicalize().unwrap_or_else(|_| canonical(entry)))
            .collect();
        let mut paths = BTreeSet::new();
        for entry in entries {
            if entry.is_dir() {
                if let Ok(leaves) = walk(&entry) {
                    paths.extend(leaves);
                }
            }
            paths.insert(entry);
        }
        paths.iter().map(|path| Row::new(OUT, path.to_string_lossy(), out_state(path))).collect()
    }
}
