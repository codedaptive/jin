// codechi:test zut
use super::*;

#[test]
fn latest_key_is_the_newest_saved_time() {
    for (tests, entries, expected, duration, keys) in [
        (
            vec!["a"], vec![("k0", 0, Some(44))],
            HashMap::from([("a".into(), Newest::Usable("k0".into()))]), Some(Some(44)), Some(BTreeSet::from(["k0"])),
        ),
        (
            vec!["a"], vec![("kn3", -3, Some(55)), ("kn1", -1, Some(66))],
            HashMap::from([("a".into(), Newest::Usable("kn1".into()))]), Some(Some(66)), Some(BTreeSet::from(["kn3", "kn1"])),
        ),
        (
            vec!["a", "a"], vec![("k1", 5, Some(11)), ("k2", 7, Some(22))],
            HashMap::from([("a".into(), Newest::Usable("k2".into()))]), Some(Some(22)), Some(BTreeSet::from(["k1", "k2"])),
        ),
        (
            vec!["a"], vec![("k1", 5, Some(11)), ("k2", 7, None)],
            HashMap::from([("a".into(), Newest::Usable("k2".into()))]), Some(None), Some(BTreeSet::from(["k1", "k2"])),
        ),
        (vec!["a"], vec![("k1", 7, Some(11)), ("k2", 7, None)], HashMap::new(), None, None),
    ] {
        let memory = Memory::default();
        {
            let mut state = memory.0.lock().unwrap();
            for &(key, time, ms) in &entries {
                let id: Key = ("a".into(), key.into());
                state.index.insert(id.clone(), (ms, time));
                state.rows.insert(id.clone(), Vec::<cjin_rows::Row>::new().into());
                let obs = cjin_store::Observation {
                    time: cjin_store::RecordTime::At(time), id: key.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: ms,
                };
                state.add_run(id, (obs, false, String::new(), None, time));
            }
        }
        let tests: Vec<String> = tests.into_iter().map(String::from).collect();
        assert_eq!(memory.latest_keys(&tests).unwrap(), expected, "{entries:?}");
        let registrations = memory.registrations_of(&tests).unwrap();
        assert_eq!(registrations.latest_key, expected, "{entries:?}");
        assert_eq!(registrations.duration_ms.get("a").copied(), duration, "{entries:?}");
        assert_eq!(registrations.by_test.get("a").map(|v| v.keys().map(String::as_str).collect::<BTreeSet<_>>()), keys, "{entries:?}");
    }
}

#[test]
fn a_tie_with_a_lost_key_is_unusable_and_answers_no_duration() {
    let memory = Memory::default();
    {
        let mut state = memory.0.lock().unwrap();
        for (key, ms) in [("k1", Some(11)), ("k2", None)] {
            let id: Key = ("a".into(), key.into());
            state.index.insert(id.clone(), (ms, 7));
            let obs = cjin_store::Observation {
                time: cjin_store::RecordTime::At(7), id: key.into(), outcome: "pass".into(), cjin: None, reason: None,
                duration_ms: ms,
            };
            state.add_run(id, (obs, false, String::new(), None, 7));
        }
        state.lost.insert(("a".into(), "k2".into()));
    }
    let registrations = memory.registrations_of(&["a".into()]).unwrap();
    assert_eq!(registrations.latest_key, HashMap::from([("a".into(), Newest::Unusable("k2".into()))]));
    assert_eq!(registrations.duration_ms, HashMap::new());
}

#[test]
fn file_times_are_kept_per_source_and_file_and_the_newest_replaces() {
    let memory = Memory::default();
    let time = |source, duration_ms| cjin_store::FileTime { source, file: "tests/a.py", duration_ms };
    let wanted: Vec<Key> = ["py:root", "py:other", "py:absent"].map(|source| (source.to_string(), "tests/a.py".to_string())).into();
    for (files, first) in [([time("py:root", 42), time("py:other", 9)], 42), ([time("py:root", 0), time("py:other", 9)], 0)] {
        assert_eq!(memory.save_runs(&[], &files), Ok(vec![]));
        assert_eq!(memory.file_times_of(&wanted), Ok(HashMap::from([(wanted[0].clone(), first), (wanted[1].clone(), 9)])));
    }
    assert_eq!(memory.file_times_of(&[]), Ok(HashMap::new()));
}
