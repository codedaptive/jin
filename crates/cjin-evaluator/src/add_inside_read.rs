use super::{folder_hash::folder_hash, Evaluator};
use cjin_rows::{ReadRows, Row, RowSource, ABSENT, UNREADABLE, WT};
use std::collections::BTreeSet;

impl Evaluator {
    pub(super) fn add_inside_read(
        &self,
        out: &mut ReadRows,
        kind: &'static str,
        rel: String,
        unresolved: bool,
        declared: bool,
        tracked: &BTreeSet<String>,
    ) {
        if unresolved {
            out.rows.push(Row::new(kind, rel, UNREADABLE));
            return;
        }
        let row = self.now(kind, &rel);
        if row.kind == WT && row.hash != ABSENT && !folder_hash(&row.hash) && !row.hash.starts_with(UNREADABLE) && !declared && !tracked.contains(&rel) && !self.ignored.contains(&rel) {
            out.untracked.push(rel);
            return;
        }
        out.rows.push(row);
    }
}
