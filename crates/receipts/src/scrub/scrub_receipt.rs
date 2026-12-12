use crate::receipt::Receipt;

use super::{scrub_message, scrub_test_name, scrub_text, ScrubContext};

pub fn scrub_receipt(mut receipt: Receipt, ctx: &ScrubContext) -> Receipt {
    for failure in receipt.tests.failures.iter_mut().chain(receipt.flaky.iter_mut()) {
        failure.name = scrub_test_name(&failure.name);
        failure.place = scrub_text(&failure.place, ctx);
        failure.message = scrub_message(&failure.message, ctx);
    }
    for name in &mut receipt.tests.missing {
        *name = scrub_test_name(name);
    }
    receipt.outcome.reason = scrub_message(&receipt.outcome.reason, ctx);
    for version in receipt.tools.values_mut() {
        *version = scrub_text(version, ctx);
    }
    for name in receipt.reach.iter_mut().flat_map(|reach| &mut reach.tests).chain(receipt.only.iter_mut().flatten()) {
        *name = scrub_test_name(name);
    }
    for entry in receipt.reach.iter_mut().flat_map(|reach| &mut reach.completeness) {
        *entry = scrub_message(entry, ctx);
    }
    receipt
}
