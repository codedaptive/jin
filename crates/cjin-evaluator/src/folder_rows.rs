use super::Evaluator;
use cjin_rows::{Row, OUT};
use std::path::Path;

impl Evaluator {
    pub(super) fn folder_rows(&self, read: &Path) -> Vec<Row> {
        self.walks.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .filter(|(dir, _)| read.starts_with(dir) || super::stored::real_path(dir).is_some_and(|real| read.starts_with(real)))
            .map(|(dir, hash)| Row::new(OUT, dir.to_string_lossy(), hash))
            .collect()
    }
}
