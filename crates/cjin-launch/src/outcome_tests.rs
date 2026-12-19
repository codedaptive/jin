// codechi:test zut
use crate::outcome::Left;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{Reason, RunError, TestRun};
use std::sync::OnceLock;
use store_memory::Memory;

#[test]
fn take_distinguishes_missing_ambiguous_and_gone_results() {
    let case = TestCase { id: "p:t".into(), runner: "p".into(), kind: TestKind::Pytest { node: "t".into() } };
    let kept = |output: &str| Some(TestRun {
        reason: Some(Reason::Reported), outcome: "fail".into(), output: output.into(), duration_ms: 1,
        why: "assertion failed".into(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(),
    });
    let pass = || Some(TestRun {
        reason: Some(Reason::Reported), outcome: "pass".into(), output: String::new(), duration_ms: 1,
        why: String::new(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(),
    });
    let unknown = |reason| Some(TestRun {
        reason: Some(reason), outcome: "error".into(), output: String::new(), duration_ms: 0,
        why: "the runner gave no result for it, so it is an error and never a pass".into(),
        rows: vec![], group: None, leftovers: vec![], input_gap: 0,
        untracked: Vec::new(),
    });
    let gone = "dropped p:t: the run of its file collected no test by that id, so it is gone and nothing is stored for it";
    for (error, expected, findings) in [
        (RunError::no_result("p:t", Reason::Exit(3)), unknown(Reason::Exit(3)), vec!["unknown test p:t"]),
        (RunError::no_result("p:t", Reason::Signal("SIGKILL".into())), unknown(Reason::Signal("SIGKILL".into())), vec!["unknown test p:t"]),
        (RunError::Partial(vec![]), unknown(Reason::Unclear), vec!["unknown test p:t"]),
        (RunError::Partial(vec![kept("boom"), kept("bang")]), kept("boom"), vec![]),
        (RunError::Partial(vec![pass(), None, kept("bang")]), unknown(Reason::Unclear), vec!["unknown test p:t"]),
        (RunError::Partial(vec![pass(), pass()]), unknown(Reason::Unclear), vec!["unknown test p:t"]),
        (RunError::gone("p:t"), None, vec![gone]),
    ] {
        let mut report = Report::default();
        let mut left = Left::default();
        let db = Memory::default();
        let unusable = OnceLock::new();
        for _ in 0..2 {
            let result = left.take(&db, &case, &[], Some(Err(error.clone())), &mut report, &unusable).unwrap();
            assert!(report.pending.is_empty(), "{error:?}");
            assert_eq!(report.findings, findings, "{error:?}");
            assert_eq!(result, expected, "{error:?}");
        }
    }
}
