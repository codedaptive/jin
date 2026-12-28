use cjin_rows::{left_out_read, written_name, Row, LIST};
use std::collections::BTreeSet;

pub fn left_out_folder(folder: &str, left_out: &BTreeSet<String>, tracked: &BTreeSet<String>) -> bool {
    left_out_read(&Row::new(LIST, written_name(folder), "-"), left_out, tracked)
}

#[cfg(test)]
#[path = "left_out_folder_tests.rs"]
mod tests;
