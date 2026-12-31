// codechi:test zut
use crate::proven_fault::proven_fault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

const GIT: &str = "4:git failed\ntool fault: git; slower path: run tests";
const TOLD: &str = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";

#[test]
fn a_stop_keeps_only_the_first_cause_and_path_for_a_repeated_fault() {
    let mut report = Report { stop_line: Some("not proven: zone:b".into()), ..Report::default() };
    for text in [GIT, "4:another git error\ntool fault: git; slower path: retry"] {
        assert_eq!(proven_fault(&mut report, RunFault::Failed(text.into()), Instant::now(), None), Ok(()));
    }
    assert_eq!(report.findings, ["git failed"]);
    assert_eq!(report.faults, [cjin_cases::ToolFault::new("git", "run tests")]);
}

#[test]
fn a_check_fault_is_returned_named_or_named_late() {
    let before = Instant::now();
    let met = before + Duration::from_secs(1);
    let after = met + Duration::from_secs(1);
    let git = || RunFault::Failed(GIT.to_owned());
    let stopped = |kind: StopKind, text: &str| RunFault::Stopped(kind, text.to_owned());
    let build = || RunFault::Failed("ting:1:build failed".to_owned());
    for (label, error, end, stop_line, expected, faults, late_faults) in [
        ("no end, no stop line", git(), None, None, Err(git()), vec![], vec![]),
        ("met before the end", git(), Some(after), None, Err(git()), vec![], vec![]),
        ("met at the end", git(), Some(met), None, Ok(()), vec!["git"], vec!["git"]),
        ("met after the end", git(), Some(before), None, Ok(()), vec!["git"], vec!["git"]),
        ("no end, a stop line", git(), None, Some("stopped"), Ok(()), vec!["git"], vec![]),
        ("told, a stop line", stopped(StopKind::Ended, TOLD), None, Some("stopped"), Ok(()), vec![], vec![]),
        ("told after the end, no stop line", stopped(StopKind::Ended, TOLD), Some(before), None, Err(stopped(StopKind::Ended, TOLD)), vec![], vec![]),
        ("told before anything started, after the end, no stop line", stopped(StopKind::Refused, TOLD), Some(before), None,
            Err(stopped(StopKind::Refused, TOLD)), vec![], vec![]),
        ("the bound after the end, no stop line", stopped(StopKind::Bound, "cut"), Some(before), None,
            Err(stopped(StopKind::Bound, "cut")), vec![], vec![]),
        ("a failure in a told stop's words, after the end", RunFault::Failed(TOLD.to_owned()), Some(before), None,
            Ok(()), vec!["internal"], vec!["internal"]),
        ("a failed build after the end, no stop line", build(), Some(before), None, Err(build()), vec![], vec![]),
    ] {
        let mut report = Report { stop_line: stop_line.map(String::from), ..Report::default() };
        let result = proven_fault(&mut report, error, met, end);
        assert_eq!(result, expected, "{label}");
        let named: Vec<&str> = report.faults.iter().map(|fault| fault.reason.as_str()).collect();
        assert_eq!(named, faults, "{label}");
        let late: Vec<&str> = report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect();
        assert_eq!(late, late_faults, "{label}");
    }
}
