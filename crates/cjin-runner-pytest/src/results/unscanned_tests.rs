use super::*;
use cjin_runner::Reason;

#[test]
fn unscanned_keeps_the_note_out_of_why() {
    let case = TestCase { id: "pytest:a".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "a".into() } };
    let run = TestRun {
        reason: Some(Reason::Exit(1)), outcome: "error".into(), why: "file run failed".into(),
        output: String::new(), duration_ms: 30_000, input_gap: 0, leftovers: vec![], rows: vec![], group: None, untracked: vec![],
    };
    let sentence = "it ran past the 30 s limit on one test and was stopped: the test is slow. Make it faster, or split it.";
    let note = "\n\nJin: scan failed, so this result keeps only the inputs the tracer saw, without pytest's own records of them.";
    for (output, stop, reason, why) in [
        ("ERROR collecting test_a.py\nE   ModuleNotFoundError: No module named 'nope'\n", None,
            Reason::Reported, "ModuleNotFoundError: No module named 'nope'"),
        (sentence, Some("slow\na"), Reason::Limit, sentence),
    ] {
        let reports = Reports::from([("a".into(), ("error".into(), output.into(), 30_000, Default::default()))]);
        let Some(RunError::Partial(kept)) = unscanned(&[&case], &reports, &run, "scan failed", stop) else { panic!("{stop:?}") };
        let test = kept[0].as_ref().unwrap();
        assert_eq!(test.reason, Some(reason));
        assert_eq!(test.why, why);
        assert!(!test.why.contains('\n'));
        assert_eq!(test.output, format!("{output}{note}"));
    }
}
