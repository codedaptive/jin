// codechi:test zut
use crate::exit_one::exit_one;
use cjin_cases::ToolFault;
use cjin_report::{Report, StopKind};

#[test]
fn exit_one_reads_the_exit_set_or_the_exit_the_report_gives() {
    for (label, report, expected) in [
        ("exit 1 set", Report { exit: 1, ..Report::default() }, true),
        ("a disputed receipt gives exit 1", Report { disputed_receipt: true, ..Report::default() }, true),
        ("a disputed receipt outranks a set exit 4", Report { exit: 4, disputed_receipt: true, ..Report::default() }, true),
        ("a failed build outranks a set exit 5", Report { exit: 5, remaining: 1, stop_kind: [StopKind::Listing].into(), ..Report::default() }, true),
        ("a bound is no exit 1", Report { exit: 5, remaining: 1, stop_kind: [StopKind::Bound].into(), ..Report::default() }, false),
        ("nothing met", Report::default(), false),
        ("a tool fault gives exit 4", Report { faults: vec![ToolFault::new("git", "run git")], ..Report::default() }, false),
        ("exit 5 set", Report { exit: 5, remaining: 1, ..Report::default() }, false),
    ] {
        assert_eq!(exit_one(&report), expected, "{label}");
    }
}
