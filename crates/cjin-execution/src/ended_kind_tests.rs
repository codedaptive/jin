// codechi:test zut
use super::kind;
use cjin_runner::StopKind::{Bound, Ended, Refused};

#[test]
fn a_run_is_ended_by_whichever_end_came_first() {
    for (label, refused, told, at_launch, at_end, expected) in [
        ("refused, the bound came first", true, true, Some(Bound), Some(Bound), Some(Bound)),
        ("refused, the stop came first", true, true, Some(Refused), Some(Ended), Some(Refused)),
        ("refused with no end read", true, true, None, None, Some(Refused)),
        ("told, the bound came first", false, true, Some(Bound), Some(Bound), Some(Bound)),
        ("told, the stop came first", false, true, Some(Refused), Some(Ended), Some(Ended)),
        ("told with no end read", false, true, None, None, Some(Ended)),
        ("launched with the bound as its limit", false, false, None, Some(Bound), Some(Bound)),
        ("ran under its own limit past the bound", false, false, Some(Bound), None, None),
        ("ran to its end", false, false, None, None, None),
    ] {
        assert_eq!(kind(refused, told, at_launch, at_end), expected, "{label}");
    }
}
