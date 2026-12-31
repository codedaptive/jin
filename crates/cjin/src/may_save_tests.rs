// codechi:test zut
use crate::may_save::may_save;
use cjin_cases::ToolFault;
use cjin_report::Report;

#[test]
fn a_save_is_allowed_unless_refused_failed_or_marked_not_kept() {
    for (row, stop_kept, not_ready, store_failed, refused, expected) in [
        ("clean report", None, false, false, false, true),
        ("refused", None, false, false, true, false),
        ("store failed", None, false, true, false, false),
        ("core marked it not kept", Some(false), false, false, false, false),
        ("store not ready", None, true, false, false, false),
        ("core's recorded outcome wins over the fault", Some(true), true, false, false, true),
        ("refused after core kept it", Some(true), false, false, true, false),
    ] {
        let mut report = Report { stop_kept, ..Report::default() };
        if not_ready { report.add_fault(ToolFault::store_not_ready()); }
        assert_eq!(may_save(&report, store_failed, refused), expected, "{row}");
    }
}
