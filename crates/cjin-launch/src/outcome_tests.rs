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
        reason: Some(Reason::Reported), outcome: "pass".into(), output: output.into(), duration_ms: 1,
        why: String::new(), rows: vec![], group: None, leftovers: vec![], input_gap: 0,
    });
    let gone = "dropped p:t: the run of its file collected no test by that id, so it is gone and nothing is stored for it";
    for (error, reason, output, findings) in [
        (RunError::no_result("p:t", Reason::Exit(3)), Some(Reason::Exit(3)), "", vec!["unknown test p:t"]),
        (RunError::no_result("p:t", Reason::Signal("SIGKILL".into())),
            Some(Reason::Signal("SIGKILL".into())), "", vec!["unknown test p:t"]),
        (RunError::Partial(vec![]), Some(Reason::Unclear), "", vec!["unknown test p:t"]),
        (RunError::Partial(vec![kept("boom"), kept("bang")]), Some(Reason::Unclear), "boom\nbang", vec![]),
        (RunError::gone("p:t"), None, "", vec![gone]),
    ] {
        let mut report = Report::default();
        let mut left = Left::default();
        let db = Memory::default();
        let unusable = OnceLock::new();
        for _ in 0..2 {
            let result = left.take(&db, &case, &[], Some(Err(error.clone())), &mut report, &unusable).unwrap();
            assert!(report.pending.is_empty(), "{error:?}");
            assert_eq!(report.findings, findings, "{error:?}");
            let Some(expected) = &reason else {
                assert!(result.is_none(), "{error:?}");
                continue;
            };
            let run = result.unwrap();
            assert_eq!(run.outcome, "error", "{error:?}");
            assert_eq!(run.reason.as_ref(), Some(expected), "{error:?}");
            assert_eq!(run.output, output, "{error:?}");
            if output.is_empty() {
                assert_eq!(run.why, "the runner gave no result for it, so it is an error and never a pass");
                assert_eq!((run.duration_ms, run.input_gap), (0, 0));
                assert!(run.rows.is_empty() && run.group.is_none() && run.leftovers.is_empty());
            }
        }
    }
}
