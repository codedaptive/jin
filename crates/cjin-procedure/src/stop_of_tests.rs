// codechi:test zut
use crate::stop_of::stop_of;
use cjin_report::StopKind;

#[test]
fn classifies_told_before_bound() {
    for (error, expected) in [
        ("ended because Jin was told to stop", Some(StopKind::Told)),
        ("status was stopped at the bound --within gave this invocation", Some(StopKind::Bound)),
        ("status was stopped at the bound --within gave this invocation because Jin was told to stop", Some(StopKind::Told)),
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.", Some(StopKind::Bound)),
        ("Ting is still building its index", None),
    ] {
        assert_eq!(stop_of(error), expected, "{error}");
    }
}
