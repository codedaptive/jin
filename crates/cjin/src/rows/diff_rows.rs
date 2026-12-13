//! The rows of a registration that changed.

use super::{Evaluator, Row};

/// Every row of `rows` whose hash now differs from the stored one: empty when the registration matches.
pub fn diff_rows<'a>(rows: &'a [Row], evaluator: &Evaluator) -> Vec<&'a Row> {
    rows.iter().filter(|row| evaluator.current(row) != row.hash).collect()
}
