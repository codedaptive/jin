// codechi:test zut
use super::run_kind;
use cjin_runner::StopKind::{Bound, Ended, Refused};

#[test]
fn a_run_has_a_stop_kind_only_when_cut_or_ended_early() {
    for (label, cut, ended, marker, expected) in [
        ("ended itself early at the bound", None, Some(Bound), Some("early"), Some(Bound)),
        ("ended itself early on a told stop", None, Some(Ended), Some("early"), Some(Ended)),
        ("one test passed its own limit", None, Some(Bound), Some("limit"), None),
        ("ran to its end with the bound as its limit", None, Some(Bound), None, None),
        ("ran to its end", None, None, None, None),
        ("cut and an early end both set, the cut decides", Some(Bound), Some(Ended), Some("early"), Some(Bound)),
        ("cut before it started", Some(Refused), Some(Refused), None, Some(Refused)),
    ] {
        assert_eq!(run_kind(cut, ended, marker), expected, "{label}");
    }
}
