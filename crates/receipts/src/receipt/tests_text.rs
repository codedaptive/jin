use serde::{Deserialize, Serialize};

use super::present::present;
use super::FailingTest;

/// The `tests` part of a receipt's JSON text (`ReceiptMirror`): `TestsPart`'s fields, with the counts left out when
/// the tests were not counted (spec s7, s10). `not_counted` is `FullReceipt`'s flag, read here so the counts can be
/// checked against it; the plain receipt writes it never, the full receipt adds it itself. Each count and the flag
/// read as `None` when the key is absent, `Some(None)` when it is `null` and `Some(Some(_))` for a value, so the
/// reader (`TestsText::into_part`) can tell a `null` from a key left out.
#[derive(Serialize, Deserialize)]
pub(super) struct TestsText {
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub(super) passed: Option<Option<u64>>,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub(super) failed: Option<Option<u64>>,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub(super) skipped: Option<Option<u64>>,
    pub(super) failures: Vec<FailingTest>,
    pub(super) list: String,
    pub(super) earlier_list: Option<String>,
    pub(super) missing: Vec<String>,
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub(super) not_counted: Option<Option<bool>>,
}
