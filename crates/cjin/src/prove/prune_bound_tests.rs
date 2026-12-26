// codechi:test zut
use super::{bound::Bound, prune_bound::prune_bound, ProveArgs};
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

#[test]
fn a_bound_stop_of_the_prune_is_work_left() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let cut = "git worktree list was stopped at the bound --within gave this invocation after 20.0 s";
    let repeat = "2 tests are left to run; repeat: cjin prove --level zut";
    let bound_stop = RunFault::Stopped(StopKind::Bound, cut.into());
    let with_fault = RunFault::Stopped(StopKind::Bound, format!("{cut}\ntool fault: git; slower path: g"));
    let told = RunFault::Stopped(StopKind::Ended, "git worktree list was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.".into());
    let locked = RunFault::Failed("4:locked".into());
    let mut failures = Vec::new();
    for (row, pruned, exit, remaining, said, expected, expected_exit, expected_findings) in [
        ("pruned", Ok(()), 0, 0, vec![], Ok(()), 0, vec![]),
        ("bound, exit 0", Err(bound_stop.clone()), 0, 2, vec![], Ok(()), 5, vec![cut, repeat]),
        ("bound, exit 5", Err(bound_stop.clone()), 5, 2, vec![repeat], Ok(()), 5, vec![repeat, cut]),
        ("bound, exit 1", Err(bound_stop), 1, 0, vec![], Ok(()), 1, vec![cut]),
        ("bound with a tool fault", Err(with_fault.clone()), 0, 2, vec![], Err(with_fault), 0, vec![]),
        ("told to stop", Err(told.clone()), 0, 2, vec![], Err(told), 0, vec![]),
        ("failed", Err(locked.clone()), 0, 2, vec![], Err(locked), 0, vec![]),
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
        let bound = Bound::new(None, Instant::now()).with_stop(|| false);
        let ended = prune_bound(pruned, &mut report, &args, &bound, 0);
        if ended != expected || report.exit != expected_exit || report.findings != expected_findings {
            failures.push(format!("{row}: ended={ended:?}, exit={}, findings={:?}", report.exit, report.findings));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
