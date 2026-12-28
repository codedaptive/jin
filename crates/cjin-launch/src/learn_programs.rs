#[cfg(test)]
#[path = "learn_programs_tests.rs"]
mod tests;

use crate::{mark::mark, WriteGate};
use cjin_cases::TestCase;
use cjin_store::Store;

pub(crate) fn learn_programs(db: &dyn Store, case: &TestCase, programs: &[String], (latch, permit): WriteGate<'_>) {
    for program in programs {
        if !latch.can_write(permit) { return; }
        if let Err(error) = db.learn_program(&case.id, program) {
            mark(latch, permit, "learn_program", error);
            return;
        }
    }
}
