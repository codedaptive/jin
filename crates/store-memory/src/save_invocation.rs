use super::State;
use cjin_store::{now_ms, Invocation};

pub(super) fn save_invocation(state: &mut State, call: &Invocation, start: Option<(i64, u32)>) {
    state.seq += 1;
    let seq = state.seq;
    let key = start.map_or_else(|| (now_ms(), std::process::id(), seq), |(ms, pid)| (ms, pid, seq));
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

#[cfg(test)]
#[path = "save_invocation_tests.rs"]
mod tests;
