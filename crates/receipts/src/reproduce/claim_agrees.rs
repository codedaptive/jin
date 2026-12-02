use super::number_agrees;
use crate::receipt::Number;

/// Whether the number in `numbers` with the claim's name agrees with the claim, the claim being the first value
/// (spec s14). No number of that name: it does not agree.
pub fn claim_agrees(claim: &Number, numbers: &[Number], tolerance: f64) -> bool {
    numbers
        .iter()
        .find(|number| number.name == claim.name)
        .is_some_and(|number| number_agrees(claim, number, tolerance))
}
