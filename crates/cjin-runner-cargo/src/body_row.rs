use super::Cargo;
use super::kept_places::BODY;
use cjin_rows::Row;

impl Cargo<'_> {
    pub(super) fn body_row(&self, file: &str) -> Option<Row> {
        let bytes = std::fs::read(self.ctx.evaluator.top().join(file)).ok()?;
        Some(Row::new(BODY, file, cjin_rows::declaration_free_hash(&bytes)))
    }
}
