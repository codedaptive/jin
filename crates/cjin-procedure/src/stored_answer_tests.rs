// codechi:test zut
use super::{stored_answer, Observation};
use crate::stored_result::StoredResult;
use cjin_report::Answer;
use cjin_store::{RecordTime, Unusable};

fn stored_answer_case(
    observations: &[(&str, &str)],
    start: i64,
    tied: bool,
    cut: Option<RecordTime>,
    failures: &[(&str, &str)],
    expected: Result<StoredResult, String>,
) {
    let seen: Vec<Observation> = (start..).zip(observations).map(|(i, (id, outcome))| Observation {
        time: RecordTime::At(if tied { start } else { i }),
        id: (*id).into(), outcome: (*outcome).into(), cjin: None, reason: None, duration_ms: None,
    }).collect();
    let result = stored_answer("py:a/test_x.py", &seen, cut, |id| {
        if let Some((_, error)) = failures.iter().find(|(failed_id, _)| *failed_id == id) {
            return Err((*error).to_string());
        }
        Ok(match id {
            "legacy" => Some("the runner did not run exactly one test: 1 skipped".into()),
            "real" => Some("failure details".into()),
            _ => None,
        })
    });
    assert_eq!(result, expected);
}

macro_rules! stored_answer_rows {
    ($($name:ident: ($observations:expr, $failures:expr, $expected:expr $(, $start:expr, $cut:expr)? $(; $tied:ident)?)),+ $(,)?) => {
        $(#[test] fn $name() { stored_answer_rows!(@case $observations, $failures, $expected $(, $start, $cut)? $(; $tied)?); })+
    };
    (@case $rows:expr, $errors:expr, $expected:expr) => {
        stored_answer_case($rows, 0, false, None, $errors, $expected);
    };
    (@case $rows:expr, $errors:expr, $expected:expr; tied) => {
        stored_answer_case($rows, 0, true, None, $errors, $expected);
    };
    (@case $rows:expr, $errors:expr, $expected:expr, $start:expr, $cut:expr) => {
        stored_answer_case($rows, $start, false, Some($cut), $errors, $expected);
    };
}

stored_answer_rows! {
    fail_newer_than_damage_answers: (&[("real", "fail")], &[],
        Ok(StoredResult::Answer(Answer { outcome: "fail".into(), reason: None, result_id: "real".into(), message: "failure details".into() })), 1, RecordTime::At(0)),
    fail_older_than_damage_is_missing: (&[("real", "fail")], &[], Ok(StoredResult::Missing), 0, RecordTime::At(1)),
    fail_tied_with_the_cut_is_missing: (&[("real", "fail")], &[], Ok(StoredResult::Missing), 1, RecordTime::At(1)),
    fail_under_an_unreadable_time_is_missing: (&[("real", "fail")], &[], Ok(StoredResult::Missing), 5, RecordTime::Unreadable),
    pass_newer_than_damage_answers: (&[("real", "pass")], &[], Ok(StoredResult::Answer(Answer { outcome: "pass".into(), reason: None, result_id: "real".into(), message: "".into() })), 1, RecordTime::At(0)),
    legacy_skip_drops_older_pass: (&[("real", "pass"), ("legacy", "error")], &[], Ok(StoredResult::Nothing)),
    damaged_skip_is_missing: (&[("legacy", "error")], &[("legacy", "its output cannot be decoded")], Ok(StoredResult::Missing)),
    damaged_newer_skip_leaves_the_pass_missing: (&[("real", "pass"), ("legacy", "error")],
        &[("legacy", "its output cannot be decoded")], Ok(StoredResult::Missing)),
    damaged_tied_before_kept_is_missing: (&[("damaged", "error"), ("real", "fail")],
        &[("damaged", "its output cannot be decoded")], Ok(StoredResult::Missing); tied),
    damaged_tied_after_kept_is_missing: (&[("real", "fail"), ("damaged", "error")],
        &[("damaged", "its output cannot be decoded")], Ok(StoredResult::Missing); tied),
    legacy_skip_alone_is_nothing: (&[("legacy", "error")], &[], Ok(StoredResult::Nothing)),
    legacy_skip_under_a_cut_is_missing: (&[("legacy", "error")], &[], Ok(StoredResult::Missing), 1, RecordTime::At(0)),
    kept_error_with_legacy_skip: (&[("real", "error"), ("legacy", "error")], &[],
        Ok(StoredResult::Answer(Answer { outcome: "error".into(), reason: None, result_id: "real".into(), message: "failure details".into() }))),
    kept_fail_with_legacy_skip: (&[("real", "fail"), ("legacy", "error")], &[],
        Ok(StoredResult::Answer(Answer { outcome: "fail".into(), reason: None, result_id: "real".into(), message: "failure details".into() }))),
    damaged_pass_output_is_missing: (&[("real", "pass")], &[("real", "its output cannot be decoded")],
        Ok(StoredResult::Missing)),
    damaged_skipped_output_is_missing: (&[("real", "skipped")], &[("real", "its output cannot be decoded")],
        Ok(StoredResult::Missing)),
    unusable_pass_output_is_an_error: (&[("real", "pass")], &[("real", &Unusable::new("deadline").to_string())],
        Err("store unusable for this call: deadline".into())),
    unusable_skipped_output_is_an_error: (&[("real", "skipped")], &[("real", &Unusable::new("deadline").to_string())],
        Err("store unusable for this call: deadline".into())),
    unreadable_error_output_is_missing: (&[("real", "error")], &[("real", "its output cannot be read")],
        Ok(StoredResult::Missing)),
    unreadable_fail_message_is_missing: (&[("real", "fail")], &[("real", "its output cannot be decoded")],
        Ok(StoredResult::Missing)),
    unusable_output_is_an_error: (&[("real", "error")], &[("real", &Unusable::new("deadline").to_string())],
        Err("store unusable for this call: deadline".into())),
    unusable_fail_message_is_an_error: (&[("real", "fail")], &[("real", &Unusable::new("deadline").to_string())],
        Err("store unusable for this call: deadline".into())),
    gone_newer_fail_leaves_the_pass: (&[("real", "pass"), ("gone", "fail")], &[],
        Ok(StoredResult::Answer(Answer { outcome: "pass".into(), reason: None, result_id: "real".into(), message: "".into() }))),
    only_gone_records_are_nothing: (&[("gone", "pass"), ("gone too", "fail")], &[], Ok(StoredResult::Nothing)),
    no_observations_is_nothing: (&[], &[], Ok(StoredResult::Nothing)),
    pass_over_unread_answers: (
        &[("old", "error"), ("real", "pass")], &[("old", "bad date")],
        Ok(StoredResult::Answer(Answer { outcome: "pass".into(), reason: None, result_id: "real".into(), message: "".into() }))),
    fail_over_unread_answers: (
        &[("old", "error"), ("real", "fail")], &[("old", "bad date")],
        Ok(StoredResult::Answer(Answer { outcome: "fail".into(), reason: None, result_id: "real".into(), message: "failure details".into() }))),
    fail_over_two_unread_answers: (
        &[("a", "error"), ("b", "error"), ("real", "fail")], &[("a", "bad date"), ("b", "no output")],
        Ok(StoredResult::Answer(Answer { outcome: "fail".into(), reason: None, result_id: "real".into(), message: "failure details".into() }))),
}
