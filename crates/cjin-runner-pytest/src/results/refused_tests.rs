// codechi:test zut
use super::refused;
use super::super::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_execution::Refused;
use cjin_rows::{Reason, Row, WT};
use cjin_runner::{RunError, TestRun};

#[test]
fn refused_selects_fatal_early_or_pending() {
    let cases = ["test_a.py::test_one", "test_a.py::test_two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let early = Reports::from([("test_a.py::test_one".into(), ("fail".into(), "failed".into(), 5, Default::default()))]);
    let pending = |tree_changed| RunError::Pending {
        message: if tree_changed {
            "left/out.rs changed while pytest:test_a.py::test_one ran. Prove again when nothing is editing the tree."
        } else { "refused" }.into(),
        fault: None, tracer_fault: false, tree_changed,
        retry_on_change: None, reads: vec![],
    };
    let partial = |hash: &str, why: &str| RunError::Partial(vec![Some(TestRun {
        reason: Some(Reason::Reported),
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), why: why.into(),
        output: "failed".into(), duration_ms: 5, rows: vec![Row::new(WT, "left/out.rs", hash)], group: None,
        untracked: Vec::new(),
    }), None]);
    for (label, reports, error, changed, expected) in [
        ("no early report", Reports::new(), pending(false), vec![], RunError::Pending {
            message: "refused".into(), fault: None, tracer_fault: false, tree_changed: false,
            retry_on_change: None, reads: vec![Row::new(WT, "left/out.rs", "hash")],
        }),
        ("fatal wins", early.clone(), RunError::Fatal("fatal".into()), vec![], RunError::Fatal("fatal".into())),
        ("early failure", early.clone(), pending(false), vec![], partial("hash", "")),
        ("edited early failure", early, pending(true), vec!["left/out.rs".into()], partial(
            cjin_rows::UNCHECKED,
            "left/out.rs changed while pytest:test_a.py::test_one ran. Prove again when nothing is editing the tree.",
        )),
    ] {
        let actual = refused(&cases.each_ref(), &reports, Refused {
            error, changed, output: String::new(), inputs: vec![Row::new(WT, "left/out.rs", "hash")],
        }, None);
        assert_eq!(actual, expected, "{label}");
    }
}
