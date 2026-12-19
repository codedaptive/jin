use cjin_rows::{Row, RowSource};

pub fn rows_current<'r>(source: &dyn RowSource, rows: impl IntoIterator<Item = &'r Row>) -> bool {
    rows.into_iter().all(|row| source.current(row) == row.hash)
}

#[cfg(test)]
#[path = "rows_current_tests.rs"]
mod tests;
