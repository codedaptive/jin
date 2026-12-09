//! tests_not_counted: whether a receipt's tests were not counted (spec s10).
use receipts::Receipt;

/// True when `receipt` is a `command` check's with no test counted: passed, failed and skipped all 0. This is exact
/// for every run that started: the runners mark a command run not counted exactly when its runner read no entries, and
/// the counts are its entries by outcome (passed, failed, skipped), so a counted command receipt totals at least 1. A
/// run that never started counted nothing either. The receipt's sealed
/// `not_counted` text leaves zeros in the struct, and no answer may show them as a count (spec s10).
pub fn tests_not_counted(receipt: &Receipt) -> bool {
    let tests = &receipt.tests;
    receipt.check.kind == "command" && tests.passed + tests.failed + tests.skipped == 0
}
