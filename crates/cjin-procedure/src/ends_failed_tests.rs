// codechi:test zut
use crate::ends_failed::ends_failed;
use cjin_report::{Report, StopKind};
use cjin_runner::RunFault;

#[test]
fn a_call_ends_failed_on_exit_one_a_real_stop_or_a_found_failure() {
    let tool = || Err(RunFault::Failed("4:a is missing\ntool fault: tool-missing; slower path: install it".into()));
    for (name, exit, stop, result, expected) in [
        ("exit 1 already", 1, None, Ok(()), true),
        ("a listing stop", 0, Some(StopKind::Listing), tool(), true),
        ("a failing test stop", 0, Some(StopKind::Failed), Ok(()), true),
        ("told to stop", 0, Some(StopKind::Told), Ok(()), false),
        ("a build stop ending", 0, None, Err(RunFault::Failed("1:a does not compile".into())), true),
        ("a tool fault ending", 0, None, tool(), false),
        ("nothing", 0, None, Ok(()), false),
    ] {
        let mut report = Report { exit, ..Report::default() };
        report.stop_kind.extend(stop);
        assert_eq!(ends_failed(&report, &result), expected, "{name}");
    }
}
