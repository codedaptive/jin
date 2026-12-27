// codechi:test zut
use crate::listing_stop::listing_stop;
use cjin_runner::StopKind::{Bound, Ended, Refused};

#[test]
fn listing_stop_records_only_a_stop_the_runner_answered() {
    let bound = "swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let ended = "swift was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let refused = "swift was not started, because Jin was told to stop; it runs again on the next call.";
    for (error, expected) in [
        (Some((bound, Some(Bound))), Some((bound, Bound))),
        (Some((bound, None)), None),
        (Some((ended, Some(Ended))), Some((ended, Ended))),
        (Some((ended, None)), None),
        (Some((refused, Some(Refused))), Some((refused, Refused))),
        (None, None),
        (Some(("1:x does not compile", None)), None),
        (Some(("4:swift tool-missing", None)), None),
        (Some(("swift exited with exit status: 1", None)), None),
    ] {
        assert_eq!(listing_stop(error).as_ref().map(|(line, kind)| (line.as_str(), *kind)), expected, "{error:?}");
    }
}
