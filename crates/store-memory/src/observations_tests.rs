// codechi:test zut
use super::Memory;
use cjin_store::{Observation, Observations, RecordTime, StoredObservation, StoredOutcome};

#[test]
fn observation_of_classifies_a_matching_ignored_test() {
    let memory = Memory::default();
    let test = "rs:pkg/test/target::other";
    memory.0.lock().unwrap().runs.insert((test.into(), "k".into()), vec![(
        Observation { time: RecordTime::At(1), id: "o".into(), outcome: "error".into(), cjin: None, reason: None },
        false, "test other ... ignored".into(), None, 1,
    )]);
    assert_eq!(memory.observation_of("o").unwrap(), Some(StoredObservation {
        id: "o".into(), test: test.into(), key: "k".into(), time: RecordTime::At(1),
        outcome: StoredOutcome::Skip, reason: None,
    }));
}
