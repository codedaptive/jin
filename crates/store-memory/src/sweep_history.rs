use super::State;
use cjin_store::{history_cutoff, KEPT_CALLS};

pub(super) fn sweep_history(state: &mut State, started: Option<i64>) {
    state.invocations.drain(..state.invocations.len().saturating_sub(KEPT_CALLS));
    if let Some(cutoff) = history_cutoff(state.invocations.first().map(|row| row.0), started.map(|ms| (ms, 0))) {
        state.findings.retain(|(_, _, tests, key)| tests.is_some() || *key >= cutoff);
    }
}
