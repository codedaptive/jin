//! dispute_not_counted: whether a dispute's tests were not counted (spec s10).
use receipts::Dispute;

use super::tests_not_counted;

/// True when any receipt of `dispute` had its tests not counted (`tests_not_counted`): then which tests both passed
/// and failed cannot be known, and the disputed answer says `not counted` in place of them (spec s10).
pub fn dispute_not_counted(dispute: &Dispute) -> bool {
    dispute.receipts.iter().any(tests_not_counted)
}
