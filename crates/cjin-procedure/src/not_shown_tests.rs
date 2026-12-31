// codechi:test zut
use crate::not_shown::not_shown;
use crate::stored_result::StoredResult;
use cjin_report::Answer;

#[test]
fn newest_outcome_not_shown_to_hold() {
    let answer = |outcome: &str| StoredResult::Answer(Answer {
        outcome: outcome.into(), result_id: "newest".into(), message: String::new(),
    });
    for (holds, newest, expected) in [
        (true, answer("fail"), None),
        (false, answer("pass"), None),
        (false, answer("fail"), Some("fail")),
        (false, answer("error"), Some("error")),
        (false, answer("disputed"), Some("disputed")),
        (false, StoredResult::Missing("newest".into()), Some("unreadable")),
        (false, StoredResult::Nothing, None),
    ] {
        assert_eq!(not_shown(holds, || Ok(newest.clone())).unwrap().as_deref(), expected, "{holds} {newest:?}");
    }
}
