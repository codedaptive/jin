// codechi:test zut
use super::{answer_of, Observation};
use cjin_store::RecordTime;

macro_rules! answers {
    ($($name:ident: ($seen:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let seen: Vec<_> = (0..).zip($seen).map(|(i, outcome)| Observation {
                time: RecordTime::At(i), id: i.to_string(), outcome: outcome.into(), cjin: None,
            }).collect();
            let answer = answer_of(&seen.iter().collect::<Vec<_>>());
            assert_eq!(answer.as_ref().map(|a| (a.outcome.as_str(), a.result_id.as_str())), $expected);
        })+
    };
}

answers! {
    pass_answers_pass: (["pass"], Some(("pass", "0"))),
    failure_answers_fail: (["fail"], Some(("fail", "0"))),
    pass_and_error_dispute: (["pass", "error"], Some(("disputed", "1"))),
}
