use super::{declared_name::declared_name, Evaluator};
use cjin_rows::{Row, RowSource, DIRECTORY, OUT, UNREADABLE};
use std::path::Path;

impl Evaluator {
    pub(super) fn outside_row(&self, read: &Path, unresolved: bool) -> Option<Row> {
        let name = declared_name(&self.entries, read).to_string_lossy().into_owned();
        if unresolved {
            return Some(Row::new(OUT, name, UNREADABLE));
        }
        let row = self.now(OUT, &name);
        (row.hash != DIRECTORY).then_some(row)
    }
}
