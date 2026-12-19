use crate::Execution;
use cjin_rows::{Row, WT};

pub(crate) fn widest_cover(ctx: &Execution<'_>, outside: &[Row]) -> Vec<Row> {
    let mut rows: Vec<_> = ctx.tracked.iter().map(|file| ctx.evaluator.now(WT, file)).collect();
    rows.extend(ctx.evaluator.list_rows(""));
    rows.extend_from_slice(outside);
    rows
}

#[cfg(test)]
#[path = "widest_cover_tests.rs"]
mod tests;
