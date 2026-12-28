use super::Cargo;
use super::kept_places::{BODY, MODULE, PLACE};
use cjin_rows::{Row, WT};

impl Cargo<'_> {
    pub(super) fn listing_holds(&self, rows: &[Row]) -> bool {
        rows.iter().filter(|r| ![PLACE, MODULE, BODY].contains(&r.kind.as_str())).all(|row| {
            super::stored_current::stored_current(self.ctx.evaluator, self.ctx.tracked, row)
                || row.kind == WT
                    && rows.iter().find(|r| r.kind == BODY && r.name == row.name).is_some_and(|body| self.body_row(&row.name).as_ref() == Some(body))
        })
    }
}

#[cfg(test)]
#[path = "listing_holds_tests.rs"]
mod tests;
