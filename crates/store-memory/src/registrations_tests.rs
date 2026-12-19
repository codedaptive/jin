// codechi:test zut
use super::*;

#[test]
fn latest_key_requires_a_unique_greatest_time() {
    let tests = [String::from("a")];
    for (entries, expected, duration) in [
        (vec![("k1", 5, 11), ("k2", 5, 22)], HashMap::<String, String>::new(), None),
        (
            vec![("k1", 5, 11), ("k2", 5, 22), ("k3", 7, 33)],
            HashMap::from([("a".into(), "k3".into())]),
            Some(33),
        ),
        (vec![("k0", 0, 44)], HashMap::from([("a".into(), "k0".into())]), Some(44)),
        (
            vec![("kn3", -3, 55), ("kn1", -1, 66)],
            HashMap::from([("a".into(), "kn1".into())]),
            Some(66),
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
        assert_eq!(memory.latest_keys(&tests).unwrap(), expected, "{entries:?}");
        let registrations = memory.registrations_of(&tests).unwrap();
        assert_eq!(registrations.latest_key, expected, "{entries:?}");
        assert_eq!(registrations.duration_ms.get("a").copied(), duration, "{entries:?}");
    }
}
