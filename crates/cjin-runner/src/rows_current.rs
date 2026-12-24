use cjin_rows::{Row, RowSource};

pub fn rows_current<'r>(evaluator: &dyn RowSource, rows: impl IntoIterator<Item = &'r Row>) -> bool {
    rows.into_iter().all(|r| !cjin_rows::never_equal(&r.hash) && evaluator.current(r) == r.hash)
}

#[cfg(test)]
#[path = "rows_current_tests.rs"]
mod tests;
