use cjin_rows::{Row, STAT, WT};
use std::collections::BTreeSet;

pub(crate) fn read_left_out(rows: &[Row], left_out: &BTreeSet<String>) -> Option<String> {
    rows.iter()
        .find(|row| matches!(row.kind.as_str(), WT | STAT) && left_out.contains(&row.name))
        .map(|row| row.name.clone())
}
