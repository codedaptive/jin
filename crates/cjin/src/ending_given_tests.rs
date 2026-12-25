// codechi:test zut
use crate::ending_given::ending_given;
use cjin_report::{Report, StopKind};

#[test]
fn core_s_told_line_is_given_whatever_the_stop_kind_and_a_bound_line_never_is() {
    let told = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    let bound = "the bound passed; tests left: py:t (1). cut. What finished is not kept.";
    let ran = cjin_runner::told_to_stop("py:t");
    for (row, kind, stop_line, finding, given) in [
        ("core's told line in the stop line", Some(StopKind::Told), Some(told), None, true),
        ("core's told line in findings under a real stop", Some(StopKind::NotProven), Some("not proven: py:t"), Some(told), true),
        ("only a bound line in the stop line", Some(StopKind::Bound), Some(bound), None, false),
        ("only a bound line in findings", Some(StopKind::Bound), None, Some(bound), false),
        ("cli's told line in findings", Some(StopKind::Told), None, Some("Jin was told to stop; it ended 1 run and launched nothing more."), true),
        ("only a run's own told line", Some(StopKind::Told), None, Some(ran.as_str()), false),
        ("none", None, None, None, false),
    ] {
        let report = Report {
            stop_kind: kind, stop_line: stop_line.map(str::to_owned), findings: finding.map(str::to_owned).into_iter().collect(),
            ..Report::default()
        };
        assert_eq!(ending_given(&report), given, "{row}");
    }
}
