use crate::receipt::{FullReceipt, Number, Repeated};

use super::{scrub_receipt, scrub_test_name, scrub_text, ScrubContext};

/// `full` safe to share: the receipt as `scrub_receipt` scrubs it, the name and unit of each number and of a
/// repeated claim (`scrub_text`), and each skipped test's name (`scrub_test_name`, as every test name is scrubbed,
/// so a list of names minus the skipped ones still matches). The values, the tolerance, a repeated receipt's id,
/// the replaces and settles ids and `not_counted` hold nothing to take out, so they stay as given. Scrub, then seal
/// (`seal_full_receipt`).
pub fn scrub_full_receipt(mut full: FullReceipt, ctx: &ScrubContext) -> FullReceipt {
    full.receipt = scrub_receipt(full.receipt, ctx);
    for name in full.skipped_tests.iter_mut() {
        *name = scrub_test_name(name);
    }
    let claim = full.reproduces.iter_mut().filter_map(|part| match &mut part.repeats {
        Repeated::Claim(number) => Some(number),
        Repeated::Receipt(_) => None,
    });
    for number in full.numbers.iter_mut().chain(claim) {
        scrub_number(number, ctx);
    }
    full
}

fn scrub_number(number: &mut Number, ctx: &ScrubContext) {
    number.name = scrub_text(&number.name, ctx);
    number.unit = scrub_text(&number.unit, ctx);
}
