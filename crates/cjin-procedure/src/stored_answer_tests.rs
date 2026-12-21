// codechi:test zut
use super::{stored_answer, Observation};
use crate::stored_result::StoredResult;
use cjin_report::Answer;
use cjin_store::Unusable;

fn stored_answer_case(
    observations: &[(&str, &str)],
    failed_id: Option<&str>,
    error: &str,
    expected: Result<StoredResult, String>,
) {
    let seen: Vec<Observation> = observations.iter().map(|(id, outcome)| Observation {
        id: (*id).into(), outcome: (*outcome).into(), cjin: None,
    }).collect();
    let result = stored_answer(&seen, |id| {
        if Some(id) == failed_id {
            return Err(error.to_string());
        }
        Ok(match id {
            "legacy" => Some("1 skipped in 1s".into()),
            "cut" => Some("1 skipped in 0.01s".into()),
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
    kept_pass_with_legacy_skip: (&[("real", "pass"), ("legacy", "skipped")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "pass".into(), result_id: "real".into(), message: "".into() }))),
    kept_error_with_legacy_skip: (&[("real", "error"), ("legacy", "skipped")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "error".into(), result_id: "real".into(), message: "failure details".into() }))),
    kept_fail_with_legacy_skip: (&[("real", "fail"), ("legacy", "error")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "fail".into(), result_id: "real".into(), message: "failure details".into() }))),
    keeps_error_with_skip_text: (&[("cut", "error")], None, "",
        Ok(StoredResult::Answer(Answer { outcome: "error".into(), result_id: "cut".into(), message: "1 skipped in 0.01s".into() }))),
    unreadable_error_output_is_missing: (&[("real", "error")], Some("real"), "record cannot be read",
        Ok(StoredResult::Missing("real".into()))),
    unreadable_fail_message_is_missing: (&[("real", "fail")], Some("real"), "record cannot be read",
        Ok(StoredResult::Missing("real".into()))),
    unusable_output_is_an_error: (&[("real", "error")], Some("real"), &Unusable::new("deadline").to_string(),
        Err(Unusable::new("deadline").to_string())),
    unusable_fail_message_is_an_error: (&[("real", "fail")], Some("real"), &Unusable::new("deadline").to_string(),
        Err(Unusable::new("deadline").to_string())),
    no_observations_is_nothing: (&[], None, "", Ok(StoredResult::Nothing)),
}
