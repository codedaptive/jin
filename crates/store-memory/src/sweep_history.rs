use super::State;
use cjin_store::KEPT_CALLS;

pub(super) fn sweep_history(state: &mut State) {
    state.invocations.drain(..state.invocations.len().saturating_sub(KEPT_CALLS));
    if let Some((oldest, ..)) = state.invocations.first() {
        state.findings.retain(|(_, _, tests, order)| tests.is_some() || order >= oldest);
    }
}
