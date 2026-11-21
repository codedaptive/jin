use crate::receipt::Receipt;

use super::{scrub_message, scrub_test_name, scrub_text, ScrubContext};

/// `receipt` safe to share: each failing test's name (`scrub_test_name`), place (`scrub_text`) and message
/// (`scrub_message`); the missing test names (`scrub_test_name`); the outcome's reason (`scrub_message`); and each
/// tool's version text (`scrub_text`). The check's definition comes from the check file, already in the
/// repository, and the hashes and machine label hold nothing to take out, so they stay as given. Scrub, then seal.
/// The parts a `FullReceipt` adds are scrubbed by `scrub_full_receipt`.
pub fn scrub_receipt(mut receipt: Receipt, ctx: &ScrubContext) -> Receipt {
    for failure in &mut receipt.tests.failures {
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
    receipt
}
