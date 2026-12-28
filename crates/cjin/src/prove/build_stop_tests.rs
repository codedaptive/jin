// codechi:test zut
use super::build_stop;
use cjin_report::{Report, StopKind};

#[test]
fn build_stop_only_for_a_listing_stop_outside_plan() {
    let cases: &[(&str, bool, &[StopKind], bool)] = &[
        ("no stop", false, &[], false),
        ("listing stop", false, &[StopKind::Listing], true),
        ("listing stop in plan", true, &[StopKind::Listing], false),
        ("failed test stop", false, &[StopKind::Failed], false),
        ("told stop", false, &[StopKind::Told], false),
        ("listing and bound stops", false, &[StopKind::Listing, StopKind::Bound], true),
    ];

    for &(name, plan, stops, expected) in cases {
        let mut report = Report::default();
        for &stop in stops {
            match stop {
                StopKind::Listing | StopKind::Failed => {
                    report.real_stop(stop, "a failed-build root line".into());
                }
                _ => {
                    report.stop_kind.insert(stop);
                }
            }
        }
        assert_eq!(build_stop(plan, &report), expected, "{name}");
    }
}
