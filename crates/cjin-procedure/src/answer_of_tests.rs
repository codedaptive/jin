// codechi:test zut
use super::{answer_of, Observation};

macro_rules! answers {
    ($($name:ident: ($seen:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let seen: Vec<_> = $seen.into_iter().enumerate().map(|(i, outcome)| Observation {
                id: i.to_string(), outcome: outcome.into(), cjin: None,
            }).collect();
            let answer = answer_of(&seen.iter().collect::<Vec<_>>());
            assert_eq!(answer.as_ref().map(|a| (a.outcome.as_str(), a.result_id.as_str())), $expected);
        })+
    };
}

answers! {
    only_skips: (["skipped", "skipped"], None),
    keeps_pass: (["pass", "skipped"], Some(("pass", "0"))),
    keeps_error_among_skips: (["skipped", "error", "skipped"], Some(("error", "1"))),
    keeps_failure: (["skipped", "fail"], Some(("fail", "1"))),
    keeps_dispute: (["pass", "error", "skipped"], Some(("disputed", "1"))),
}
