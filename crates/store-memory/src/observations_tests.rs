// codechi:test zut
use super::Memory;
use cjin_store::{Observation, Observations, Recorded, RecordTime, RegistrationIndex, SavedRun, StoredObservation, StoredOutcome};

#[test]
fn observation_of_classifies_a_matching_ignored_test() {
    let memory = Memory::default().with_kinds([("rs".into(), "cargo".into())].into());
    let test = "rs:pkg/test/target::other";
    memory.0.lock().unwrap().add_run((test.into(), "k".into()), (
        Observation { time: RecordTime::At(1), id: "o".into(), outcome: "error".into(), cjin: None, reason: None, duration_ms: None },
        false, "test other ... ignored".into(), Some((("rs".into(), "root".into()), 1)), 1,
    ));
    assert_eq!(memory.observation_of("o").unwrap(), Some(StoredObservation {
        id: "o".into(), test: test.into(), key: "k".into(), time: RecordTime::At(1),
        outcome: StoredOutcome::Skip, reason: None,
    }));
}

#[test]
fn saves_with_an_empty_runner_use_each_test_id_for_kind() {
    let cases = [("r:x", "skipped"), (":x", "error"), ("r", "error")];
    for (name, replacing) in [("made with", false), ("replacing", true)] {
        let reader = Memory::default();
        let memory = reader.clone().with_kinds([("".into(), "swift".into()), ("r".into(), "swift".into())].into());
        let runs = cases.map(|(test, _)| SavedRun {
            test, key: "k", rows: &[], duration_ms: Some(1), platform: "local",
            outcome: "error", reason: None, caller: "", group: None,
            output: "the test was skipped when run, so it proves nothing",
        });
        let ids = if replacing {
            memory.save_runs_replacing(&runs, "", "", &[], &[], &[], &[]).unwrap()
        } else {
            memory.save_runs_made_with(&runs, "", "", &[], &[]).unwrap()
        };
        let observations = reader.observations_of(&cases.map(|(test, _)| test.into())).unwrap();
        for (i, (test, expected)) in cases.into_iter().enumerate() {
            assert!(matches!(&observations[&(test.into(), "k".into())][..],
                [Recorded::Read(row)] if row.id == ids[i] && row.outcome == expected), "{name} {test}");
        }
    }
}

#[test]
fn clear_tests_only_clears_exact_test_names() {
    let memory = Memory::default();
    for (test, id, output) in [("a", "a-id", "a output"), ("ab", "ab-id", "ab output")] {
        let obs = Observation { time: RecordTime::At(1), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
        memory.0.lock().unwrap().add_run((test.into(), "k".into()), (obs, false, output.into(), None, 1));
    }
    assert_eq!(memory.clear_tests(&["a".into()]), Ok(1));
    assert_eq!(memory.output_for("a-id"), Ok(None));
    assert_eq!(memory.output_for("ab-id"), Ok(Some("ab output".into())));
    assert_eq!(memory.observations_of(&["ab".into()]).unwrap(), [( ("ab".into(), "k".into()), vec![
        Recorded::Read(Observation { time: RecordTime::At(1), id: "ab-id".into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None })
    ])].into());
}

#[test]
fn a_saved_observation_keeps_an_unmeasured_duration_apart_from_zero() {
    for duration_ms in [None, Some(0), Some(42)] {
        let memory = Memory::default();
        memory.save_run(&SavedRun {
            test: "t", key: "k", rows: &[], duration_ms, platform: "local",
            outcome: "pass", reason: None, output: "", caller: "", group: None,
        }, &[]).unwrap();
        let observations = memory.observations_of(&["t".into()]).unwrap();
        assert!(matches!(&observations[&("t".into(), "k".into())][..],
            [Recorded::Read(row)] if row.duration_ms == duration_ms), "{duration_ms:?}");
        assert_eq!(memory.registrations_of(&["t".into()]).unwrap().duration_ms, [("t".into(), duration_ms)].into());
    }
}
