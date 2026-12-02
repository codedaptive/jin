use super::{saved_json, RunCount, Savings};
use crate::json::json_text;

#[test]
fn writes_counted_in_order_then_the_savings_in_contract_order() {
    let counts = [
        RunCount { check: "unit".to_string(), chars: 4000, started_ms: 0, wall_seconds: Some(7.0), ran: true, receipt: "r1".to_string() },
        RunCount { check: "lint \"x\"".to_string(), chars: 1200, started_ms: 0, wall_seconds: Some(30.0), ran: false, receipt: "r2".to_string() },
    ];
    let s = Savings {
        runs: 2,
        runs_made: 1,
        runs_answered: 1,
        baseline_chars: 5200,
        output_chars: 400,
        baseline_tokens: 1300,
        output_tokens: 100,
        tokens_saved: 1200,
        percent: 92,
        seconds_saved: 30,
    };
    assert_eq!(
        json_text(&saved_json(&counts, &s)),
        r#"{"counted":[{"check":"unit","chars":4000,"ran":true},{"check":"lint \"x\"","chars":1200,"ran":false}],"runs":2,"runs_made":1,"runs_answered":1,"baseline_chars":5200,"output_chars":400,"baseline_tokens":1300,"output_tokens":100,"tokens_saved":1200,"percent":92,"seconds_saved":30}"#
    );
}

#[test]
fn no_counts_gives_an_empty_counted() {
    assert_eq!(
        json_text(&saved_json(&[], &Savings::default())),
        r#"{"counted":[],"runs":0,"runs_made":0,"runs_answered":0,"baseline_chars":0,"output_chars":0,"baseline_tokens":0,"output_tokens":0,"tokens_saved":0,"percent":0,"seconds_saved":0}"#
    );
}
