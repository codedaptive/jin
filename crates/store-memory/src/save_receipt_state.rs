use super::run_by_id::run_by_id;
use super::{selected, State};
use cjin_store::{classify_outcome, test_kind, Receipt, RunnerKinds, StoredOutcome, REFUSED_RECEIPT};

pub(super) fn save_receipt_state(state: &mut State, receipt: &Receipt, kinds: &RunnerKinds) -> Result<String, String> {
    let id = receipt.id();
    for held in &receipt.tests {
        let key = if held.result.is_empty() {
            selected(&state.runs, Some(std::slice::from_ref(&held.test)))
                .find(|(_, runs)| runs.iter().any(|(o, ..)| o.id == held.result)).map(|(k, _)| k.clone())
        } else {
            run_by_id(state, &held.result).filter(|(key, _)| key.0 == held.test).map(|(key, _)| key.clone())
        };
        let Some(key) = key else { continue };
        let kind = test_kind(kinds, &key.0);
        if state.runs[&key].iter().any(|(obs, forgotten, output, _, _)| {
            let Ok(stored) = classify_outcome(kind, obs.outcome.clone(), &key.0, || Ok::<_, std::convert::Infallible>([output]));
            !forgotten && obs.outcome != "pass" && stored != StoredOutcome::Skip
        }) {
            return Err(format!("{REFUSED_RECEIPT}{} is disputed: a run of the same code did not pass.", held.test));
        }
    }
    if let Some(child) = receipt.children.iter().find(|child| !state.standing_receipts().any(|(key, _)| key == *child)) {
        return Err(format!("{REFUSED_RECEIPT}the receipt below it, {}, no longer holds.", &child[..child.len().min(12)]));
    }
    if !state.standing_receipts().any(|(key, _)| *key == id) {
        if state.doomed.remove(&id) {
            state.receipts.retain(|(key, _)| *key != id);
        }
        state.receipt_envs.remove(&id);
        state.receipt_configs.remove(&id);
        state.receipts.push((id.clone(), receipt.clone()));
    }
    Ok(id)
}

#[cfg(test)]
#[path = "save_receipt_state_tests.rs"]
mod tests;
