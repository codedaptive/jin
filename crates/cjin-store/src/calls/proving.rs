use crate::{CallKind, CallState};

pub fn proving(state: &CallState) -> bool {
    matches!(state, CallState::Open(start, _) if start.kind == CallKind::Prove)
}
