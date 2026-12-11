use receipts::{differing_caller_env, key_of, ReceiptKey, RunScope, StoredReceipt, Verdict};
use std::collections::BTreeMap;

pub(crate) fn caller_env_differs(
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    platform: &str,
    asked: Option<&BTreeMap<String, Option<String>>>,
) -> Option<(String, Vec<String>)> {
    let asked = asked?;
    let newest = candidates
        .iter()
        .filter(|stored| matches!(stored.scope, RunScope::Whole | RunScope::NoCheckFile))
        .filter(|stored| stored.receipt.outcome.verdict != Verdict::NotAvailable)
        .filter(|stored| stored.receipt.reach.is_none() && stored.receipt.only.is_none())
        .filter(|stored| stored.receipt.platform == platform && key_of(&stored.receipt) == *key)
        .max_by(|a, b| (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id)))?;
    let names = differing_caller_env(&newest.receipt, asked);
    (!names.is_empty()).then(|| (newest.receipt.id.clone(), names))
}
