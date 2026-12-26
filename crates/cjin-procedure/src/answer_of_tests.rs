// codechi:test zut
use super::{answer_of, Observation};
use cjin_rows::Reason;
use cjin_store::RecordTime;

macro_rules! answers {
    ($($name:ident: ($seen:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let seen: Vec<_> = (0..).zip($seen).map(|(i, (outcome, reason))| Observation {
                time: RecordTime::At(i), id: i.to_string(), outcome: outcome.into(), cjin: None, reason,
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
}
