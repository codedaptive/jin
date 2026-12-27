// codechi:test zut
use super::refused;
use super::super::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_execution::Refused;
use cjin_rows::{Reason, Row, WT};
use cjin_runner::{Ending, RunError, TestRun};

#[test]
fn refused_selects_fatal_early_or_pending() {
    let cases = ["test_a.py::test_one", "test_a.py::test_two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let early = Reports::from([("test_a.py::test_one".into(), ("fail".into(), "failed".into(), 5, Default::default()))]);
    let pending = || RunError::from(Ending::Pending {
        message: "refused".into(), fault: None, tracer_fault: false, tree_changed: false,
        retry_on_change: None, reads: vec![],
    });
    for (label, reports, error, expected) in [
        ("no early report", Reports::new(), pending(), RunError::from(Ending::Pending {
            message: "refused".into(), fault: None, tracer_fault: false, tree_changed: false,
            retry_on_change: None, reads: vec![Row::new(WT, "left/out.rs", "hash")],
        })),
        ("fatal wins", early.clone(), RunError::from(Ending::Fatal("fatal".into())), RunError::from(Ending::Fatal("fatal".into()))),
        ("early failure", early, pending(), RunError::from(Ending::Partial).with_kept(vec![Some(TestRun {
            reason: Some(Reason::Reported),
            leftovers: vec![], input_gap: 0, outcome: "fail".into(), why: String::new(),
            output: "failed".into(), duration_ms: 5, rows: vec![Row::new(WT, "left/out.rs", "hash")], group: None,
            untracked: Vec::new(), fault: None,
        }), None])),
    ] {
        let actual = refused(&cases.each_ref(), &reports, Refused {
            error, inputs: vec![Row::new(WT, "left/out.rs", "hash")],
        });
        assert_eq!(actual, expected, "{label}");
    }
}
