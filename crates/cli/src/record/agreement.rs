//! agreement: whether a reproduce's run agrees with what it repeated, and the numbers that did not.
use receipts::{claim_agrees, receipt_agrees, FullReceipt, Number};

use super::Against;
use crate::report::PastNumber;

/// Whether `second` reproduces `against` within `tolerance` (spec s14): a receipt by `receipts::receipt_agrees`
/// (the verdict and every first number), a claim by `receipts::claim_agrees`. Beside it, each first number (the
/// receipt's numbers in order, or the claim) that `claim_agrees` rejects, with `second`'s number of the same name
/// (`None` when it printed none). A differing verdict alone leaves that list empty.
pub fn agreement(second: &FullReceipt, against: &Against, tolerance: f64) -> (bool, Vec<PastNumber>) {
    let (agreed, firsts): (bool, &[Number]) = match against {
        Against::Receipt(first) => (receipt_agrees(first, second, tolerance), &first.numbers),
        Against::Claim(claim) => (claim_agrees(claim, &second.numbers, tolerance), std::slice::from_ref(claim)),
    };
    let past = firsts
        .iter()
        .filter(|first| !claim_agrees(first, &second.numbers, tolerance))
        .map(|first| PastNumber {
            first: first.clone(),
            second: second.numbers.iter().find(|number| number.name == first.name).cloned(),
        })
        .collect();
    (agreed, past)
}
