// codechi:test zut
use crate::listing_stop::listing_stop;
use cjin_runner::StopKind::{Bound, Ended, Refused};

#[test]
fn listing_stop_distinguishes_the_cause_and_keeps_the_bound_message_alone() {
    let bound = "swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let ended = "swift was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let refused = "swift was not started, because Jin was told to stop; it runs again on the next call.";
    let told_line = Some(("s:a listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", Ended));
    for (error, told, expected) in [
        (Some((bound, Some(Bound))), false, Some((bound, Bound))),
        (Some((bound, Some(Bound))), true, told_line),
        (Some((bound, None)), false, None),
        (Some((ended, Some(Ended))), false, Some((ended, Ended))),
        (Some((ended, None)), false, None),
        (Some((refused, Some(Refused))), true, Some((refused, Refused))),
        (None, false, None),
        (None, true, told_line),
        (Some(("1:x does not compile", None)), false, None),
        (Some(("1:x does not compile", None)), true, told_line),
        (Some(("4:swift tool-missing", None)), false, None),
        (Some(("4:swift tool-missing", None)), true, told_line),
        (Some(("swift exited with exit status: 1", None)), true, told_line),
    ] {
        let stop = listing_stop("s:a", error, told);
        assert_eq!(stop.as_ref().map(|(line, kind)| (line.as_str(), *kind)), expected, "{error:?}, told={told}");
    }
}
