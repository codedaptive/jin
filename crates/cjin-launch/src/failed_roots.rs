#[cfg(test)]
#[path = "failed_roots_tests.rs"]
mod tests;

mod attempt;
mod contains;
mod note;
mod root;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

pub(super) struct FailedRoots<'a> {
    roots: &'a BTreeMap<String, String>,
    failed: Mutex<BTreeSet<String>>,
    runners: Mutex<BTreeSet<String>>,
}

impl<'a> FailedRoots<'a> {
    pub(super) fn new(roots: &'a BTreeMap<String, String>) -> Self {
        Self { roots, failed: Mutex::default(), runners: Mutex::default() }
    }
}
