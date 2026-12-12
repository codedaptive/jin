use serde_json::Value;

use crate::receipt::{Reach, RunScope, StoredReceipt, Verdict};

use super::fixture_stored;

/// A reach run's receipt with `fixture_key`, reached from base commit `ba5e` with no tests selected, carrying
/// `base_receipt`, in the directory with scope `Reach`, for the lookup's tests.
pub(in crate::lookup) fn fixture_reach(
    id: &str,
    platform: &str,
    started_ms: u64,
    verdict: Verdict,
    base_receipt: Value,
) -> StoredReceipt {
    let mut stored = fixture_stored(id, platform, started_ms, verdict);
    stored.scope = RunScope::Reach;
    stored.receipt.selection = "reach".into();
    stored.receipt.reach = Some(Reach {
        base: "ba5e".into(),
        tests: Vec::new(),
        base_receipt,
        completeness: Vec::new(),
    });
    stored
}
