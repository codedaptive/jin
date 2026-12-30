use super::run_by_id::run_by_id;
use super::{selected, Key, State};
use cjin_store::{classify_outcome, test_kind, HeldTest, PendingRuns, Receipt, RunnerKinds, StoredOutcome, REFUSED_RECEIPT};

fn held_key<'a>(state: &'a State, held: &'a HeldTest) -> Result<Option<&'a Key>, String> {
    if held.result.is_empty() {
        return Ok(selected(&state.runs, Some(std::slice::from_ref(&held.test)))
            .find(|(_, runs)| runs.iter().any(|(o, ..)| o.id == held.result)).map(|(key, _)| key));
    }
    let found = run_by_id(state, &held.result).filter(|(key, _)| key.0 == held.test);
    if PendingRuns::is_staged_id(&held.result) && found.is_none_or(|(_, run)| run.1) {
        return Err(format!("{REFUSED_RECEIPT}{} has no settled result.", held.test));
    }
    Ok(found.map(|(key, _)| key))
}

pub(super) fn save_receipt_state(state: &mut State, receipt: &Receipt, kinds: &RunnerKinds) -> Result<String, String> {
    let id = receipt.id();
    for held in &receipt.tests {
        let Some(key) = held_key(state, held)? else { continue };
        let kind = test_kind(kinds, &key.0);
        if state.runs[key].iter().any(|(obs, forgotten, output, _, _)| {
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
    } else {
        move_if_older(state, receipt, &id);
    }
    Ok(id)
}

fn move_if_older(state: &mut State, receipt: &Receipt, id: &str) {
    if state.standing_receipts().rfind(|(_, r)| r.node == receipt.node && r.level == receipt.level)
        .is_some_and(|(key, _)| key == id) {
        return;
    }
    if let Some(position) = state.receipts.iter().position(|(key, _)| key == id) {
        let entry = state.receipts.remove(position);
        state.receipts.push(entry);
    }
}

#[cfg(test)]
#[path = "save_receipt_state_tests.rs"]
mod tests;
