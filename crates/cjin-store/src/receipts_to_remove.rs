use crate::KEPT_CODES;
use std::collections::BTreeSet;

pub fn receipts_to_remove(receipts: &[(String, String, i64)], live: &BTreeSet<String>) -> BTreeSet<String> {
    let mut newest: Vec<_> = receipts.iter().collect();
    newest.sort_unstable_by_key(|receipt| std::cmp::Reverse(receipt.2));
    let mut kept = BTreeSet::new();
    for (_, code, _) in newest {
        kept.insert(code);
        if kept.len() == KEPT_CODES {
            break;
        }
    }
    receipts.iter()
        .filter(|(id, code, _)| !kept.contains(code) && !live.contains(id))
        .map(|(id, _, _)| id.clone())
        .collect()
}

#[cfg(test)]
#[path = "receipts_to_remove_tests.rs"]
mod tests;
