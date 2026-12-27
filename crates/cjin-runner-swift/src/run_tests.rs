// codechi:test zut
use crate::{result::result, End, TestRun};

#[test]
fn skips_have_no_error_in_complete_or_stopped_runs() {
    let base = TestRun {
        reason: None, leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
        duration_ms: 0, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    };
    for (outcome, overhead, why) in [("skipped", 0, ""), ("skipped", 10, ""), ("error", 0, "diagnostic")] {
        let end = End { outcome: outcome.into(), why: "diagnostic".into(), ..End::default() };
        let run = result(&end, &base, overhead);
        assert_eq!((run.outcome.as_str(), run.why.as_str()), (outcome, why), "{overhead}");
    }
}
