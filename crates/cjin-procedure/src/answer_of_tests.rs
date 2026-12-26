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
    only_skips: (["skipped", "skipped"], None),
    keeps_pass: (["pass", "skipped"], Some(("pass", "0"))),
    keeps_failure: (["skipped", "fail"], Some(("fail", "1"))),
    keeps_dispute: (["pass", "error", "skipped"], Some(("disputed", "1"))),
}
