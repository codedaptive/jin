// codechi:test zut
use super::*;

#[test]
fn latest_key_requires_a_unique_greatest_time() {
    for (tests, entries, expected, duration, keys) in [
        (
            vec!["a"], vec![("k1", 5, 11), ("k2", 5, 22)],
            HashMap::<String, Newest>::new(), None, None,
        ),
        (
            vec!["a"], vec![("k1", 5, 11), ("k2", 5, 22), ("k3", 7, 33)],
            HashMap::from([("a".into(), Newest::Usable("k3".into()))]), Some(33), Some(BTreeSet::from(["k1", "k2", "k3"])),
        ),
        (
            vec!["a"], vec![("k0", 0, 44)],
            HashMap::from([("a".into(), Newest::Usable("k0".into()))]), Some(44), Some(BTreeSet::from(["k0"])),
        ),
        (
            vec!["a"], vec![("kn3", -3, 55), ("kn1", -1, 66)],
            HashMap::from([("a".into(), Newest::Usable("kn1".into()))]), Some(66), Some(BTreeSet::from(["kn3", "kn1"])),
        ),
        (
            vec!["a", "a"], vec![("k1", 5, 11), ("k2", 7, 22)],
            HashMap::from([("a".into(), Newest::Usable("k2".into()))]), Some(22), Some(BTreeSet::from(["k1", "k2"])),
        ),
    ] {
        let memory = Memory::default();
        {
            let mut state = memory.0.lock().unwrap();
            for &(key, time, ms) in &entries {
                let id: Key = ("a".into(), key.into());
                state.index.insert(id.clone(), (ms, time));
                state.rows.insert(id, Vec::<cjin_rows::Row>::new().into());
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
