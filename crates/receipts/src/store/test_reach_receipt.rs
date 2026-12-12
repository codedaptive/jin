use serde_json::json;

use crate::receipt::{seal_receipt, Reach, SealedReceipt};

/// A reach run's receipt for the store's tests: `sealed`'s receipt with selection `reach` and a reach member from
/// `base`, sealed again under its new id.
pub(crate) fn test_reach_receipt(sealed: &SealedReceipt, base: &str) -> SealedReceipt {
    let mut receipt = sealed.receipt.clone();
    receipt.selection = "reach".into();
    receipt.reach = Some(Reach {
        base: base.into(),
        tests: vec!["tests/a.rs".into()],
        base_receipt: json!({"id": "6eaa04fe3e6e095c"}),
        completeness: Vec::new(),
    });
    seal_receipt(receipt)
}
