// codechi:test zut
use crate::listing_stop::listing_stop;

#[test]
fn listing_stop_distinguishes_the_cause_and_keeps_the_bound_message_alone() {
    let bound = "swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let stopped = Some("s:a listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.");
    for (error, told, expected) in [
        (Some(bound), false, Some("swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.")),
        (Some(bound), true, stopped),
        (Some("swift was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), false,
            Some("swift was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        (None, false, None),
        (None, true, stopped),
        (Some("1:x does not compile"), false, None),
        (Some("1:x does not compile"), true, stopped),
        (Some("4:swift tool-missing"), false, None),
        (Some("4:swift tool-missing"), true, stopped),
        (Some("swift exited with exit status: 1"), true, stopped),
    ] {
        assert_eq!(listing_stop("s:a", error, told).as_deref(), expected, "{error:?}, told={told}");
    }
}
