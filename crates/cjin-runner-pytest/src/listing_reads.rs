use cjin_rows::{ReadRows, Row};
use std::collections::HashSet;

pub(crate) fn listing_reads(read: ReadRows, now: &dyn Fn(&str) -> Row) -> Vec<Row> {
    let mut rows = read.rows;
    let mut seen = HashSet::new();
    for file in &read.untracked {
        if seen.insert(file) {
            rows.push(now(file));
        }
    }
    rows
}

#[cfg(test)]
#[path = "listing_reads_tests.rs"]
mod tests;
