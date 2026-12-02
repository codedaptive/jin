use crate::receipt::Receipt;

use super::{scrub_message, scrub_test_name, scrub_text, ScrubContext};

/// `receipt` safe to share: each failing and each flaky test's name (`scrub_test_name`), place (`scrub_text`) and
/// message (`scrub_message`); the missing test names (`scrub_test_name`); the outcome's reason (`scrub_message`); each
/// tool's version text (`scrub_text`); each test a reach run selected and each name an `--only` run was given
/// (`scrub_test_name`, spec s7 scrub paragraph). The check's
/// definition comes from the check file, already in the repository, and the hashes and machine label hold nothing
/// to take out, so they stay as given; so do a reach run's base, a commit id, and its base receipt, which was
/// shared before and so already scrubbed. Scrub, then seal.
/// The parts a `FullReceipt` adds are scrubbed by `scrub_full_receipt`.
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
    receipt
}
