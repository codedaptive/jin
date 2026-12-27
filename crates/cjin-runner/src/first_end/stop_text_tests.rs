// codechi:test zut
use crate::stop_text;
use crate::StopKind::{Bound, Ended, PassedOver, Refused};

#[test]
fn stop_text_says_which_end_stopped_it() {
    for (kind, text) in [
        (Bound, "x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none."),
        (Refused, "x was not started, because Jin was told to stop; it runs again on the next call."),
        (Ended, "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        (PassedOver, "the time left did not fit the tests left"),
    ] {
        assert_eq!(stop_text(kind, "x"), text, "{kind:?}");
    }
}
