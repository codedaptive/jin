use crate::during_look;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, ABSENT, WT};
use cjin_runner::Runner;
use cjin_store::StoredInventory;
use std::collections::BTreeSet;

pub(crate) fn gone_tests(runner: &dyn Runner, config: &RunnerConfig, stored: &[StoredInventory], current: &dyn Fn(&Row) -> String)
    -> Result<BTreeSet<String>, String> {
    during_look(|| {
        let mut gone = BTreeSet::new();
        for inventory in stored {
            for test in &inventory.tests {
                let Some(case) = TestCase::parse(test, config) else { continue };
                let file = runner.stored_file_of(&case)?.unwrap_or_else(|| case.file());
                let read = inventory.rows.iter().find(|row| row.kind == WT && row.name == file && row.hash != ABSENT);
                if read.is_some_and(|row| current(row) == ABSENT) {
                    gone.insert(test.clone());
                }
            }
        }
        Ok(gone)
    })
}

#[cfg(test)]
#[path = "gone_tests_tests.rs"]
mod tests;
