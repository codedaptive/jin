use crate::{stop_text, RunFault, StopKind};

pub fn stopped_fault(kind: StopKind, what: &str) -> RunFault {
    RunFault::Stopped(kind, stop_text(kind, what))
}
