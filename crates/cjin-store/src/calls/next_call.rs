use crate::{CallState, CallWrite};

pub fn next_call(state: &CallState, wrote: bool) -> CallWrite<'_> {
    match state {
        CallState::Tagged(start) if wrote => CallWrite::Open(start),
        CallState::Open(start, id) if wrote => CallWrite::Renew(start, *id),
        CallState::Untagged | CallState::Tagged(_) | CallState::Open(..) | CallState::AgedOut(..) => CallWrite::Nothing,
    }
}
