use super::State;
use cjin_store::hold_times;
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(super) fn remove_standing_on(state: &mut State, tests: &[&str], own: Option<i64>, now: SystemTime) {
    let mut doomed: BTreeSet<String> = state.standing_receipts()
        .filter(|(_, r)| r.tests.iter().any(|t| tests.contains(&t.test.as_str())))
        .map(|(id, _)| id.clone()).collect();
    if doomed.is_empty() {
        return;
    }
    loop {
        let above: Vec<String> = state.standing_receipts()
            .filter(|(id, r)| !doomed.contains(id) && r.children.iter().any(|c| doomed.contains(c)))
            .map(|(id, _)| id.clone()).collect();
        if above.is_empty() {
            break;
        }
        doomed.extend(above);
    }
    let (_, cutoff) = hold_times(now);
    for (&call, (written, held)) in &state.call_holds {
        if Some(call) == own || *written < cutoff {
            continue;
        }
        for id in &held.receipts {
            if let Some(deferred) = doomed.take(id) {
                state.doomed.insert(deferred);
            }
        }
    }
    state.delete_receipts(&doomed);
}

#[cfg(test)]
#[path = "remove_standing_on_tests.rs"]
mod tests;
