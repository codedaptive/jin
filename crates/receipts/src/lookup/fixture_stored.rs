use crate::receipt::{RunScope, StoredReceipt, Verdict};

use super::fixture_receipt;

/// A receipt of a whole run, in the directory, with `fixture_key`, for the lookup's tests.
pub(in crate::lookup) fn fixture_stored(id: &str, platform: &str, started_ms: u64, verdict: Verdict) -> StoredReceipt {
    StoredReceipt {
        receipt: fixture_receipt(id, platform, started_ms, verdict),
        scope: RunScope::Whole,
        in_directory: true,
    }
}
