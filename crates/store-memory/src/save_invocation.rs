use super::{now_ms::now_ms, State};
use cjin_store::Invocation;

pub(super) fn save_invocation(state: &mut State, call: &Invocation, started: Option<i64>) {
    state.seq += 1;
    let key = started.map_or_else(|| (now_ms(), state.seq), |ms| (ms, 0));
    let at = state.invocations.partition_point(|row| row.0 <= key);
    state.invocations.insert(at, (
        key,
        call.caller.into(),
        call.kind.into(),
        call.reason.into(),
        call.picked,
        call.answered,
        call.ran,
        call.refused,
        call.seconds,
    ));
}
