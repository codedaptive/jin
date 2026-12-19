use crate::{Row, LIST, STAT, WT};
use std::collections::BTreeSet;

pub fn left_out_read(row: &Row, left_out: &BTreeSet<String>, tracked: &BTreeSet<String>) -> bool {
    matches!(row.kind.as_str(), WT | STAT | LIST)
        && (left_out.contains(&row.name) || folder_left_out(&row.name, left_out, tracked))
}

fn folder_left_out(folder: &str, left_out: &BTreeSet<String>, tracked: &BTreeSet<String>) -> bool {
    let prefix = if matches!(folder, "" | ".") { String::new() } else { format!("{folder}/") };
    let mut files = tracked.range(prefix.clone()..).take_while(|name| name.starts_with(&prefix)).peekable();
    files.peek().is_some() && files.all(|name| left_out.contains(name))
}

#[cfg(test)]
#[path = "left_out_read_tests.rs"]
mod left_out_read_tests;
