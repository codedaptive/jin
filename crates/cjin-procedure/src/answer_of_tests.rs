// codechi:test zut
use super::{answer_of, Observation};
use cjin_rows::Reason;
use cjin_store::RecordTime;

macro_rules! answers {
    ($($name:ident: ($seen:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let seen: Vec<_> = (0..).zip($seen).map(|(i, (outcome, reason))| Observation {
                time: RecordTime::At(i), id: i.to_string(), outcome: outcome.into(), cjin: None, reason, duration_ms: None,
            }).collect();
            let answer = answer_of(&seen.iter().collect::<Vec<_>>());
            assert_eq!(answer.as_ref().map(|a| (a.outcome.as_str(), a.result_id.as_str(), a.reason.clone())), $expected);
        })+
    };
}

answers! {
    pass_answers_pass: ([("pass", None)], Some(("pass", "0", None))),
    failure_answers_fail: ([("fail", None)], Some(("fail", "0", None))),
    pass_and_error_dispute: ([("pass", None), ("error", None)], Some(("disputed", "1", None))),
    chosen_reason: ([("fail", None), ("fail", Some(Reason::Exit(3)))], Some(("fail", "1", Some(Reason::Exit(3))))),
    skipped_alone_answers_nothing: ([("skipped", None)], None::<(&str, &str, Option<Reason>)>),
    a_pass_after_a_skip_answers_the_pass: ([("skipped", None), ("pass", None)], Some(("pass", "1", None))),
    fail_and_skip_answer_fail: ([("fail", None), ("skipped", None)], Some(("fail", "0", None))),
    a_dispute_names_the_fail_not_a_newer_skip: ([("fail", None), ("skipped", None), ("pass", None)], Some(("disputed", "0", None))),
}
