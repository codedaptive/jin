use serde_json::Value;

use crate::key::ReceiptKey;
use crate::receipt::{id_matches_text, key_of, shared_scope, Receipt, RunScope, StoredReceipt, Verdict};

use super::CheckRules;

/// Whether `stored` is a sound reach receipt for the check on `key` under `rules`, counted together with the base
/// receipt it carries under `--reach-ok` (spec s13): it was stored with scope `Reach`, carries a reach member and no
/// `only` names (a reach member stored under any other scope is a partial or foreign run and never counts), its own
/// verdict is `proven`, it has this key, and, when the check names `platforms`, it comes from one of them. Its carried
/// base receipt must be a whole run (`shared_scope` reads it as `Whole`: selection neither `reach` nor `only`, and
/// neither a reach member nor `only` names of its own), be `proven`, have the same definition hash, and have the id of
/// its own text: the id is checked over the carried JSON as it is, never over a struct written back out, so a base
/// receipt edited after sealing does not count.
pub(crate) fn reach_counts(stored: &StoredReceipt, key: &ReceiptKey, rules: &CheckRules) -> bool {
    let receipt = &stored.receipt;
    let Some(reach) = &receipt.reach else {
        return false;
    };
    stored.scope == RunScope::Reach
        && receipt.only.is_none()
        && receipt.outcome.verdict == Verdict::Proven
        && key_of(receipt) == *key
        && (rules.platforms.is_empty() || rules.platforms.contains(&receipt.platform))
        && base_sound(&reach.base_receipt, &receipt.check.definition_hash)
}

/// Whether the carried base receipt is a `proven` whole run with `definition_hash`, its id matching its own text.
fn base_sound(base_receipt: &Value, definition_hash: &str) -> bool {
    let Ok(base) = serde_json::from_value::<Receipt>(base_receipt.clone()) else {
        return false;
    };
    base.outcome.verdict == Verdict::Proven
        && base.check.definition_hash == definition_hash
        && shared_scope(&base) == RunScope::Whole
        && id_matches_text(base_receipt)
}
