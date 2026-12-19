use super::Memory;
use cjin_store::{Receipt, Receipts, REFUSED_RECEIPT};
use std::collections::BTreeSet;

impl Receipts for Memory {
    fn save_receipt(&self, receipt: &Receipt) -> Result<String, String> {
        self.access("save_receipt", false, |state| {
            let id = receipt.id();
            for held in &receipt.tests {
                let key = state.runs.iter().find(|(_, runs)| runs.iter().any(|(o, _, _)| o.id == held.result)).map(|(k, _)| k.clone());
                let Some(key) = key.filter(|k| k.0 == held.test) else { continue };
                if state.runs[&key].iter().any(|(obs, forgotten, output)| {
                    let Ok(skipped) = cjin_rows::skip(&obs.outcome, || Ok::<_, std::convert::Infallible>([output]));
                    !forgotten && obs.outcome != "pass" && !skipped
                }) {
                    return Err(format!("{REFUSED_RECEIPT}{} is disputed: a run of the same code did not pass.", held.test));
                }
            }
            if let Some(child) = receipt.children.iter().find(|child| !state.receipts.iter().any(|(key, _)| key == *child)) {
                return Err(format!("{REFUSED_RECEIPT}the receipt below it, {}, no longer holds.", &child[..child.len().min(12)]));
            }
            if !state.receipts.iter().any(|(key, _)| *key == id) {
                state.receipts.push((id.clone(), receipt.clone()));
                super::prune_receipts::prune_receipts(state, &receipt.node, &receipt.level);
            }
            Ok(id)
        })
    }

    fn receipt(&self, id: &str) -> Result<Option<Receipt>, String> {
        self.access("receipt", true, |state| Ok(state.receipts.iter().find(|(key, _)| key == id).map(|(_, r)| r.clone())))
    }

    fn receipt_for(&self, node: &str, level: &str, code: &str) -> Result<Option<Receipt>, String> {
        self.access("receipt_for", true, |state| {
            Ok(state.receipts.iter().rev().find(|(_, r)| r.node == node && r.level == level && r.code == code)
                .map(|(_, r)| r.clone()))
        })
    }

    fn latest_receipt(&self, node: &str, level: &str) -> Result<Option<Receipt>, String> {
        self.access("latest_receipt", true, |state| Ok(state.receipts.iter().rev().find(|(_, r)| r.node == node && r.level == level).map(|(_, r)| r.clone())))
    }
}

pub(super) fn remove_standing_on(receipts: &mut Vec<(String, Receipt)>, tests: &[&str]) {
    let mut doomed: BTreeSet<String> =
        receipts.iter().filter(|(_, r)| r.tests.iter().any(|t| tests.contains(&t.test.as_str()))).map(|(id, _)| id.clone()).collect();
    loop {
        let above: Vec<String> = receipts.iter()
            .filter(|(id, r)| !doomed.contains(id) && r.children.iter().any(|c| doomed.contains(c)))
            .map(|(id, _)| id.clone()).collect();
        if above.is_empty() {
            break;
        }
        doomed.extend(above);
    }
    receipts.retain(|(id, _)| !doomed.contains(id));
}
