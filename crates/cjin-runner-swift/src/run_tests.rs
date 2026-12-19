// codechi:test zut
use super::{test_run, End, TestRun};

#[test]
fn skips_have_no_error_in_complete_or_stopped_runs() {
    let base = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
        duration_ms: 0, rows: vec![], group: None,
    };
    for (outcome, overhead, why) in [("skipped", 0, ""), ("skipped", 10, ""), ("error", 0, "diagnostic")] {
        let end = End { outcome: outcome.into(), why: "diagnostic".into(), ..End::default() };
        let run = test_run(&end, &base, overhead);
        assert_eq!((run.outcome.as_str(), run.why.as_str()), (outcome, why), "{overhead}");
    }
}
