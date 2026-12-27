// codechi:test zut
use super::Memory;
use cjin_store::{Observation, Observations, Recorded, RecordTime, StoredObservation, StoredOutcome};

#[test]
fn observation_of_classifies_a_matching_ignored_test() {
    let memory = Memory::default();
    let test = "rs:pkg/test/target::other";
    memory.0.lock().unwrap().add_run((test.into(), "k".into()), (
        Observation { time: RecordTime::At(1), id: "o".into(), outcome: "error".into(), cjin: None, reason: None },
        false, "test other ... ignored".into(), None, 1,
    ));
    assert_eq!(memory.observation_of("o").unwrap(), Some(StoredObservation {
        id: "o".into(), test: test.into(), key: "k".into(), time: RecordTime::At(1),
        outcome: StoredOutcome::Skip, reason: None,
    }));
}

#[test]
fn clear_tests_only_clears_exact_test_names() {
    let memory = Memory::default();
    for (test, id, output) in [("a", "a-id", "a output"), ("ab", "ab-id", "ab output")] {
        let obs = Observation { time: RecordTime::At(1), id: id.into(), outcome: "pass".into(), cjin: None, reason: None };
        memory.0.lock().unwrap().add_run((test.into(), "k".into()), (obs, false, output.into(), None, 1));
    }
    assert_eq!(memory.clear_tests(&["a".into()]), Ok(1));
    assert_eq!(memory.output_for("a-id"), Ok(None));
    assert_eq!(memory.output_for("ab-id"), Ok(Some("ab output".into())));
    assert_eq!(memory.observations_of(&["ab".into()]).unwrap(), [( ("ab".into(), "k".into()), vec![
        Recorded::Read(Observation { time: RecordTime::At(1), id: "ab-id".into(), outcome: "pass".into(), cjin: None, reason: None })
    ])].into());
}
