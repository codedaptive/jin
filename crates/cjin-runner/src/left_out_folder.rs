use cjin_rows::{left_out_read, Row, LIST};
use std::collections::BTreeSet;

pub fn left_out_folder(folder: &str, left_out: &BTreeSet<String>, tracked: &BTreeSet<String>) -> bool {
    left_out_read(&Row::new(LIST, if folder.is_empty() { "." } else { folder }, "-"), left_out, tracked)
}

#[cfg(test)]
#[path = "left_out_folder_tests.rs"]
mod tests;
