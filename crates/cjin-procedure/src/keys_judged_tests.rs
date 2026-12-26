// codechi:test zut
use super::{keys_judged, Observed, StoredResult};
use cjin_report::Answer;
use cjin_store::{MissingHistory, Observation, RecordTime};
use std::collections::{BTreeMap, HashMap};

#[test]
fn only_the_requested_tests_keys_are_judged_and_only_unanswered_histories_are_kept() {
    let pass = Observed::Read(vec![Observation {
        id: "p".into(), outcome: "pass".into(), time: RecordTime::At(1), cjin: None,
    }]);
    let damaged = Observed::Missing(MissingHistory {
        unread: vec![("d".into(), "damaged".into())], readable: vec![],
    });
    for (test, history, answers, unanswered) in [
        ("t", pass, BTreeMap::from([("k", StoredResult::Answer(Answer {
            result_id: "p".into(), outcome: "pass".into(), message: String::new(),
        }))]), HashMap::new()),
        ("t", damaged.clone(), BTreeMap::from([("k", StoredResult::Missing)]),
            HashMap::from([(("t".into(), "k".into()), damaged.clone())])),
        ("other", damaged, BTreeMap::new(), HashMap::new()),
    ] {
        let observations = HashMap::from([((test.into(), "k".into()), history)]);
        let result = keys_judged("t", &observations, |_| Ok(Some(String::new())), |_| Err("damaged".into()));
        assert_eq!(result, Ok((answers, unanswered)), "{observations:?}");
    }
}
