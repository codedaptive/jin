use super::Evaluator;
use cjin_rows::{Row, OUT};
use std::path::Path;

impl Evaluator {
    pub(super) fn folder_rows(&self, read: &Path) -> Vec<Row> {
        self.walks.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .filter(|(dir, _)| read.starts_with(dir) || super::entry_forms::entry_forms(dir).iter().any(|form| read.starts_with(form)))
            .map(|(dir, hash)| Row::new(OUT, dir.to_string_lossy(), hash))
            .collect()
    }
}
