// codechi:test zut
use crate::stop_kept::stop_kept;
use cjin_report::{Report, StopKind};

#[test]
fn only_a_told_or_bound_stop_says_whether_it_was_kept() {
    for (kind, kept, expected) in [
        (Some(StopKind::Told), true, Some(true)),
        (Some(StopKind::Told), false, Some(false)),
        (Some(StopKind::Bound), true, Some(true)),
        (Some(StopKind::Bound), false, Some(false)),
        (Some(StopKind::Failed), true, None),
        (Some(StopKind::Listing), false, None),
        (Some(StopKind::NotProven), true, None),
        (None, true, None),
        (None, false, None),
    ] {
        let mut report = Report { stop_kind: kind.into_iter().collect(), stop_kept: Some(!kept), ..Report::default() };
        stop_kept(&mut report, kept);
        assert_eq!(report.stop_kept, expected, "{kind:?} {kept}");
    }
}
