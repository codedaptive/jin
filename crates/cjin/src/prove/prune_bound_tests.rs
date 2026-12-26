// codechi:test zut
use super::{bound::Bound, prune_bound::prune_bound, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault};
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
    let told_saved = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    let bound_stop = RunFault::Stopped(StopKind::Bound, cut.into());
    let with_fault = RunFault::Stopped(StopKind::Bound, format!("{cut}\ntool fault: git; slower path: g"));
    let unnamed_fault = RunFault::Stopped(StopKind::Bound, format!("{cut}\ntool fault: two words; slower path: g"));
    let told = RunFault::Stopped(StopKind::Ended, "git worktree list was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into());
    let locked = RunFault::Failed("4:locked".into());
    let mut failures = Vec::new();
    for (row, pruned, ending_set, exit, remaining, said, expected, expected_exit, expected_findings, expected_faults, signal, launched, expected_stop) in [
        ("pruned", Ok(()), false, 0, 0, vec![], Ok(()), 0, vec![], vec![], RUNNING, 0, None),
        ("bound, exit 0", Err(bound_stop.clone()), false, 0, 2, vec![], Ok(()), 5, vec![cut, repeat], vec![], RUNNING, 0, None),
        ("bound, then told to stop", Err(bound_stop.clone()), false, 0, 2, vec![], Ok(()), 5, vec![cut, repeat], vec![], STOPPED, 1, Some(told_saved)),
        ("bound, exit 5", Err(bound_stop.clone()), false, 5, 2, vec![repeat], Ok(()), 5, vec![cut, repeat], vec![], RUNNING, 0, None),
        ("bound, exit 1", Err(bound_stop.clone()), false, 1, 0, vec![], Ok(()), 1, vec![cut], vec![], RUNNING, 0, None),
        ("bound with a tool fault", Err(with_fault.clone()), false, 0, 2, vec![], Ok(()), 4, vec![cut], vec![ToolFault::new("git", "g")], RUNNING, 0, None),
        ("bound with a fault line that does not parse", Err(unnamed_fault), false, 0, 2, vec![], Ok(()), 4, vec![cut], vec![ToolFault::internal()], RUNNING, 0, None),
        ("told to stop", Err(told.clone()), false, 0, 2, vec![], Err(told.clone()), 0, vec![], vec![], RUNNING, 0, None),
        ("failed", Err(locked.clone()), false, 0, 2, vec![], Err(locked), 0, vec![], vec![], RUNNING, 0, None),
        ("error path, exit 1", Err(bound_stop.clone()), true, 1, 0, vec![], Ok(()), 1, vec![cut], vec![], RUNNING, 0, None),
        ("error path, exit 4", Err(bound_stop.clone()), true, 4, 2, vec![], Ok(()), 4, vec![cut], vec![], RUNNING, 0, None),
        ("error path, bound with a tool fault", Err(with_fault), true, 4, 2, vec![], Ok(()), 4, vec![cut], vec![ToolFault::new("git", "g")], RUNNING, 0, None),
        ("error path, repeat line kept", Err(bound_stop), true, 4, 2, vec![repeat], Ok(()), 4, vec![repeat, cut], vec![], RUNNING, 0, None),
        ("error path, told stop ignored", Err(told.clone()), true, 4, 2, vec![], Err(told), 4, vec![], vec![], RUNNING, 0, None),
    ] {
        let mut report = Report { exit, remaining, findings: said.into_iter().map(str::to_owned).collect(), ..Report::default() };
        if exit == 1 {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        let bound = Bound::new(None, Instant::now()).with_stop(signal);
        let proved = Proved { launched, stopped: launched, ..Default::default() };
        let ended = prune_bound(pruned, &mut report, &args, &bound, &proved, ending_set);
        if ended != expected || report.exit != expected_exit || report.findings != expected_findings
            || report.faults != expected_faults || report.refusal.is_some()
            || report.stop_line.as_deref() != expected_stop
        {
            failures.push(format!("{row}: ended={ended:?}, exit={}, findings={:?}, faults={:?}, refusal={:?}, stop_line={:?}",
                report.exit, report.findings, report.faults, report.refusal, report.stop_line));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
