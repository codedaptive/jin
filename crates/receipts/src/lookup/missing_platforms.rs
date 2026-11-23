use std::collections::BTreeMap;

use crate::receipt::{verdict_answers, StoredReceipt};

/// The named platforms, in the order named and each once, whose newest attempt is absent or does not answer.
pub(crate) fn missing_platforms(named: &[String], newest: &BTreeMap<&str, &StoredReceipt>) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for platform in named {
        let answers = newest.get(platform.as_str()).is_some_and(|newest| verdict_answers(newest.receipt.outcome.verdict));
        if !answers && !missing.contains(platform) {
            missing.push(platform.clone());
        }
    }
    missing
}
