// codechi:test zut
use crate::finish_left_out::finish_left_out;
use cjin_report::Report;

#[test]
fn finish_left_out_cases() {
    for (label, exit, unknown, earlier, names, expected, first) in [
        ("failure kept", 1, false, false, vec!["py:a/v2"], 1, Some("left-out")),
        ("stale pass", 0, false, false, vec!["a/f"], 4, Some("left-out")),
        ("stale fault", 4, true, false, vec![], 5, None),
        ("earlier fault first", 0, false, true, vec!["a/f"], 4, Some("internal")),
        ("nothing left out", 0, false, false, vec![], 0, None),
    ] {
        let mut report = Report { exit, total_unknown: unknown, ..Report::default() };
        if earlier {
            report.add_fault(cjin_cases::ToolFault::internal());
        }
        finish_left_out(&mut report, names.into_iter().map(String::from).collect());
        assert_eq!(report.exit, expected, "{label}");
        if let Some(reason) = first {
            assert_eq!(report.faults[0].reason, reason, "{label}");
        }
        assert_eq!(report.faults.len(), usize::from(first.is_some()) + usize::from(earlier), "{label}");
        if earlier {
            assert_eq!(report.faults[1].reason, "left-out", "{label}");
        }
    }
}
