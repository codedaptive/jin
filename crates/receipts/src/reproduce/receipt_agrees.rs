use super::{claim_agrees, verdict_agrees};
use crate::receipt::FullReceipt;

/// Whether `second` reproduces `first` (spec s14): the verdict agrees and every number of `first` has a
/// same-named number in `second` that agrees with it. Numbers only `second` has are ignored.
pub fn receipt_agrees(first: &FullReceipt, second: &FullReceipt, tolerance: f64) -> bool {
    verdict_agrees(first.receipt.outcome.verdict, second.receipt.outcome.verdict)
        && first.numbers.iter().all(|number| claim_agrees(number, &second.numbers, tolerance))
}
