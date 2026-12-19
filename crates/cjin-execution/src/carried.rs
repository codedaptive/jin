use cjin_rows::{Row, OUT};
use std::collections::BTreeSet;
use std::path::Path;

pub fn carried(outside: &[Row], rows: &[Row]) -> Vec<Row> {
    let read: BTreeSet<_> = rows.iter().filter(|row| row.kind == OUT)
        .map(|row| Path::new(&row.name)).collect();
    let mut carried: Vec<_> = outside.iter().filter(|row| {
        let path = Path::new(&row.name);
        read.range(path..).next().is_some_and(|name| name.starts_with(path))
    }).cloned().collect();
    carried.sort_unstable();
    carried.dedup();
    carried
}

#[cfg(test)]
#[path = "carried_tests.rs"]
mod tests;
