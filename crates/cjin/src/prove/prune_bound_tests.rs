// codechi:test zut
use super::{bound::Bound, prune_bound::prune_bound, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault, STORE_NOT_READY};
use cjin_procedure::Proved;
use cjin_report::{Ran, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn a_bound_stop_of_the_prune_is_work_left() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let cut = "git worktree list was stopped at the bound --within gave this invocation after 20.0 s";
    let repeat = "2 tests are left to run; repeat: cjin prove --level zut";
    let told_saved = "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved.";
    let told_unkept = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    let not_ready = ToolFault::new(STORE_NOT_READY, "the same command once the store is ready");
    let bound_stop = RunFault::Stopped(StopKind::Bound, cut.into());
    let with_fault = RunFault::Stopped(StopKind::Bound, format!("{cut}\ntool fault: git; slower path: g"));
    let unnamed_fault = RunFault::Stopped(StopKind::Bound, format!("{cut}\ntool fault: two words; slower path: g"));
    let told = RunFault::Stopped(StopKind::Ended, "git worktree list was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into());
    let locked = RunFault::Failed("4:locked".into());
    let mut failures = Vec::new();
    for (row, pruned, ending_set, exit, remaining, said, expected, expected_exit, expected_findings, expected_faults, signal, launched, stopped, expected_stop, expected_kept, faults) in [
        ("pruned", Ok(()), false, 0, 0, vec![], Ok(()), 0, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("bound, exit 0", Err(bound_stop.clone()), false, 0, 2, vec![], Ok(()), 5, vec![cut, repeat], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("bound, then told to stop", Err(bound_stop.clone()), false, 0, 2, vec![], Ok(()), 5, vec![cut, repeat], vec![], STOPPED, 1, 0, Some(told_saved), Some(true), vec![]),
        ("bound, then told to stop, store not ready", Err(bound_stop.clone()), false, 4, 2, vec![], Ok(()), 4, vec![told_unkept, cut], vec![not_ready.clone()], STOPPED, 2, 1, None, Some(false), vec![not_ready]),
        ("bound, exit 5", Err(bound_stop.clone()), false, 5, 2, vec![repeat], Ok(()), 5, vec![cut, repeat], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("bound, nothing left", Err(bound_stop.clone()), false, 0, 0, vec![], Ok(()), 0, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("bound, nothing left, then told to stop", Err(bound_stop.clone()), false, 0, 0, vec![], Ok(()), 5, vec![], vec![], STOPPED, 1, 0, Some(told_saved), Some(true), vec![]),
        ("bound, exit 1", Err(bound_stop.clone()), false, 1, 0, vec![], Ok(()), 1, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("bound with a tool fault, nothing left", Err(with_fault.clone()), false, 0, 0, vec![], Ok(()), 4, vec![], vec![ToolFault::new("git", "g")], RUNNING, 0, 0, None, None, vec![]),
        ("bound with a tool fault", Err(with_fault.clone()), false, 0, 2, vec![], Ok(()), 4, vec![cut], vec![ToolFault::new("git", "g")], RUNNING, 0, 0, None, None, vec![]),
        ("bound with a fault line that does not parse", Err(unnamed_fault), false, 0, 2, vec![], Ok(()), 4, vec![cut], vec![ToolFault::internal()], RUNNING, 0, 0, None, None, vec![]),
        ("told to stop", Err(told.clone()), false, 0, 2, vec![], Err(told.clone()), 0, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("failed", Err(locked.clone()), false, 0, 2, vec![], Err(locked), 0, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("error path, exit 1", Err(bound_stop.clone()), true, 1, 0, vec![], Ok(()), 1, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("error path, exit 4", Err(bound_stop.clone()), true, 4, 2, vec![], Ok(()), 4, vec![cut], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("error path, bound with a tool fault", Err(with_fault.clone()), true, 4, 2, vec![], Ok(()), 4, vec![cut], vec![ToolFault::new("git", "g")], RUNNING, 0, 0, None, None, vec![]),
        ("error path, repeat line kept", Err(bound_stop), true, 4, 2, vec![repeat], Ok(()), 4, vec![repeat, cut], vec![], RUNNING, 0, 0, None, None, vec![]),
        ("error path, told stop ignored", Err(told.clone()), true, 4, 2, vec![], Err(told), 4, vec![], vec![], RUNNING, 0, 0, None, None, vec![]),
    ] {
        let mut report = Report { exit, remaining, faults, findings: said.into_iter().map(str::to_owned).collect(), ..Report::default() };
        if exit == 1 {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), reason: None, why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        let bound = Bound::new(None, Instant::now()).with_stop(signal);
        let proved = Proved { launched, stopped, ..Default::default() };
        let ended = prune_bound(pruned, &mut report, &args, &bound, &proved, ending_set);
        if ended != expected || report.exit != expected_exit || report.findings != expected_findings
            || report.faults != expected_faults || report.refusal.is_some()
            || report.stop_line.as_deref() != expected_stop || report.stop_kept != expected_kept
        {
            failures.push(format!("{row}: ended={ended:?}, exit={}, findings={:?}, faults={:?}, refusal={:?}, stop_line={:?}, stop_kept={:?}",
                report.exit, report.findings, report.faults, report.refusal, report.stop_line, report.stop_kept));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let unknown_repeat = "how many tests are left to run is not yet known; repeat: cjin prove --level zut";
    for (row, pruned, expected_exit, expected_findings, expected_faults) in [
        ("unknown total", Err(RunFault::Stopped(StopKind::Bound, cut.into())), 5, vec![unknown_repeat], vec![]),
        ("unknown total with tool fault", Err(with_fault), 4, vec![], vec![ToolFault::new("git", "g")]),
    ] {
        let mut report = Report {
            exit: 5, remaining: 0, total_unknown: true, findings: vec![unknown_repeat.into()], ..Default::default()
        };
        let bound = Bound::new(None, Instant::now()).with_stop(RUNNING);
        let ended = prune_bound(pruned, &mut report, &args, &bound, &Proved::default(), false);
        assert_eq!(ended, Ok(()), "{row}");
        assert_eq!(report.exit, expected_exit, "{row}");
        assert_eq!(report.findings, expected_findings, "{row}");
        assert_eq!(report.faults, expected_faults, "{row}");
    }
}
