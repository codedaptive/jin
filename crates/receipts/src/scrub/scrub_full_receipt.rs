use crate::receipt::{FullReceipt, Number, Repeated};

use super::{scrub_receipt, scrub_text, ScrubContext};

/// `full` safe to share: the receipt as `scrub_receipt` scrubs it, and the name and unit of each number and of a
/// repeated claim (`scrub_text`). The values, the tolerance and a repeated receipt's id hold nothing to take out,
/// so they stay as given. Scrub, then seal (`seal_full_receipt`).
pub fn scrub_full_receipt(mut full: FullReceipt, ctx: &ScrubContext) -> FullReceipt {
    full.receipt = scrub_receipt(full.receipt, ctx);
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
