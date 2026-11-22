use crate::signature::SignatureStatus;

use super::Standing;

/// Where a check stands on one key with the signature of the receipt that stands (`signed_standing_for_key`).
#[derive(Clone, Debug, PartialEq)]
pub struct SignedStanding {
    pub standing: Standing,
    /// The signature status of the receipt in `standing.receipt`; `None` when no receipt stands.
    pub signature: Option<SignatureStatus>,
}
