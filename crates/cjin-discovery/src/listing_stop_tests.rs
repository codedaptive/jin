// codechi:test zut
use crate::listing_stop::listing_stop;

#[test]
fn listing_stop_distinguishes_the_cause_and_names_only_bound_skips() {
    let unlisted: &[String] = &["s:a".into(), "s:b".into()];
    let bound = "swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let stopped = Some("s:a listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.");
    for (error, told, roots, expected) in [
        (Some(bound), false, unlisted, Some("swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\n\
            listing was stopped at the bound --within gave this invocation before 2 roots were listed: s:a, s:b; they are listed on the next call.")),
        (Some(bound), false, &unlisted[..1], Some("swift was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\n\
            listing was stopped at the bound --within gave this invocation before 1 root was listed: s:a; it is listed on the next call.")),
        (Some(bound), true, unlisted, stopped),
        (Some("swift was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), false, unlisted,
            Some("swift was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        (None, false, unlisted, None),
        (None, true, unlisted, stopped),
        (Some("1:x does not compile"), false, unlisted, None),
        (Some("1:x does not compile"), true, unlisted, stopped),
        (Some("4:swift tool-missing"), false, unlisted, None),
        (Some("4:swift tool-missing"), true, unlisted, stopped),
        (Some("swift exited with exit status: 1"), true, unlisted, stopped),
    ] {
        assert_eq!(listing_stop("s:a", error, told, roots).as_deref(), expected,
            "{error:?}, told={told}, roots={roots:?}");
    }
}
