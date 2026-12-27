use super::{settled, Row};
use std::collections::BTreeSet;

pub fn pinned(row: &Row, _tracked: &BTreeSet<String>) -> bool {
    settled(row)
}

#[cfg(test)]
#[path = "pinned_tests.rs"]
mod pinned_tests;
