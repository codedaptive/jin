// codechi:test zut
use crate::{stopped_fault, RunFault, StopKind};

#[test]
fn stopped_fault_carries_the_kind_and_its_text() {
    for (kind, text) in [
        (StopKind::Bound, "x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none."),
        (StopKind::Refused, "x was not started, because Jin was told to stop; it runs again on the next call."),
        (StopKind::Ended, "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
    ] {
        assert_eq!(stopped_fault(kind, "x"), RunFault::Stopped(kind, text.into()));
    }
}
