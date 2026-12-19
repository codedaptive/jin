// codechi:test zut
use super::{stored_answer, Observation};
use crate::stored_result::StoredResult;
use cjin_report::Answer;

fn stored_answer_case(
    observations: &[(&str, &str)],
    failed_id: Option<&str>,
    error: &str,
    expected: Result<StoredResult, String>,
) {
    let seen: Vec<Observation> = observations.iter().map(|(id, outcome)| Observation {
        id: (*id).into(), outcome: (*outcome).into(),
    }).collect();
    let result = stored_answer(&seen, |id| {
        if Some(id) == failed_id {
            return Err(error.to_string());
        }
        Ok(match id {
            "legacy" => Some("1 skipped in 1s".into()),
            "real" => Some("failure details".into()),
            _ => None,
        })
    });
    assert_eq!(result, expected);
}

macro_rules! stored_answer_rows {
    ($($name:ident: ($observations:expr, $failed_id:expr, $error:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { stored_answer_case($observations, $failed_id, $error, $expected); })+
    };
}

stored_answer_rows! {
    kept_pass_with_legacy_skip: (&[("real", "pass"), ("legacy", "error")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "pass".into(), result_id: "real".into(), message: "".into() }))),
    kept_error_with_legacy_skip: (&[("real", "error"), ("legacy", "error")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "error".into(), result_id: "real".into(), message: "failure details".into() }))),
    kept_fail_with_legacy_skip: (&[("real", "fail"), ("legacy", "error")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "fail".into(), result_id: "real".into(), message: "failure details".into() }))),
    unreadable_error_output_is_missing: (&[("real", "error")], Some("real"), "record cannot be read",
        Ok(StoredResult::Missing("real".into()))),
    unreadable_fail_message_is_missing: (&[("real", "fail")], Some("real"), "record cannot be read",
        Ok(StoredResult::Missing("real".into()))),
    unusable_during_counted_is_missing: (&[("real", "error")], Some("real"), "store unusable for this call: deadline",
        Ok(StoredResult::Missing("real".into()))),
    unusable_during_counted_names_the_failed_read: (&[("real", "pass"), ("broken", "error"), ("legacy", "error")],
        Some("broken"), "store unusable for this call: deadline", Ok(StoredResult::Missing("broken".into()))),
    unusable_fail_message_is_missing: (&[("real", "fail")], Some("real"), "store unusable for this call: deadline",
        Ok(StoredResult::Missing("real".into()))),
    no_observations_is_nothing: (&[], None, "", Ok(StoredResult::Nothing)),
}
