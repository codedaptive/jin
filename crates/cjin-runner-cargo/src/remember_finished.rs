use crate::call_store::CallStore;
use cjin_cases::TestCase;
use cjin_runner::TestRun;
use std::collections::BTreeSet;

pub(super) fn remember_finished(
    store: &CallStore, run: &TestRun, cases: &[&TestCase], names: &[&str], new: &BTreeSet<String>,
) {
    for case in super::learned_cases::learned_cases(run, cases, names) {
        store.remember(&case.id, new);
    }
}

#[cfg(test)]
#[path = "remember_finished_tests.rs"]
mod tests;
