// codechi:test zut
use super::{stored_answer, Observation};

#[test]
fn legacy_errors_do_not_dispute_or_hide_results() {
    for (outcome, expected) in [("pass", "pass"), ("error", "error"), ("fail", "fail")] {
        let seen = [Observation { id: "real".into(), outcome: outcome.into() },
            Observation { id: "legacy".into(), outcome: "error".into() }];
        let answer = stored_answer(&seen, |id| Ok((id == "legacy").then(|| "1 skipped in 1s".into()))).unwrap().unwrap();
        assert_eq!((answer.outcome.as_str(), answer.result_id.as_str()), (expected, "real"));
    }
}
