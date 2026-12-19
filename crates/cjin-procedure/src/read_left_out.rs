use cjin_rows::Row;
use std::collections::BTreeSet;

pub(crate) fn read_left_out(
    rows: &[Row], left_out: &BTreeSet<String>, tracked: &BTreeSet<String>,
) -> Option<String> {
    rows.iter()
        .find(|row| cjin_rows::left_out_read(row, left_out, tracked))
        .map(|row| row.name.clone())
}
