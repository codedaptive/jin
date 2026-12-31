use super::{Cargo, Row};

impl Cargo<'_> {
    pub(super) fn rows_current<'r>(&self, rows: impl IntoIterator<Item = &'r Row>) -> bool {
        rows.into_iter().all(|r| self.ctx.evaluator.current(r) == r.hash)
    }
}
