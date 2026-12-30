// codechi:test zut
use super::{keys_judged, StoredResult};
use cjin_report::Answer;
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded};
use std::collections::{BTreeMap, HashMap};

#[test]
fn only_the_requested_tests_keys_are_judged_and_only_unanswered_histories_are_kept() {
    let pass = vec![Recorded::Read(Observation {
        id: "p".into(), outcome: "pass".into(), time: RecordTime::At(1), cjin: None, reason: None, duration_ms: None,
    })];
    let damaged = vec![Recorded::Damaged(DamagedRecord {
        id: "d".into(), time: RecordTime::At(1), reason: "damaged".into(),
    })];
    for (test, history, answers, unanswered) in [
        ("t", pass, BTreeMap::from([("k", StoredResult::Answer(Answer {
            result_id: "p".into(), outcome: "pass".into(), message: String::new(), reason: None,
        }))]), HashMap::new()),
        ("t", damaged.clone(), BTreeMap::from([("k", StoredResult::Missing)]),
            HashMap::from([(("t".into(), "k".into()), damaged.clone())])),
        ("other", damaged, BTreeMap::new(), HashMap::new()),
    ] {
        let observations = HashMap::from([((test.into(), "k".into()), history)]);
        let result = keys_judged("t", &observations, |_| Ok(Some(String::new())));
        assert_eq!(result, Ok((answers, unanswered)), "{observations:?}");
        println!("{observations:?}: passed");
    }
}
