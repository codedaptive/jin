// codechi:test zut
use super::test_answers::test_answers;
use cjin_store::{MissingHistory, Newest, Observation, Observed, RecordTime::At, Registrations, StoredObservation, StoredOutcome};
use std::cell::Cell;
use std::collections::BTreeMap;

fn missing(unread: &[(&str, &str)]) -> Observed {
    let unread = unread.iter().map(|(id, reason)| (id.to_string(), reason.to_string())).collect();
    Observed::Missing(MissingHistory { unread, readable: vec![] })
}

fn read(rows: &[(i64, &str, &str)]) -> Observed {
    Observed::Read(rows.iter().map(|(time, id, outcome)| Observation {
        time: At(*time), id: id.to_string(), outcome: outcome.to_string(), cjin: None,
    }).collect())
}

#[test]
fn each_key_is_answered_once_and_each_record_named_under_the_first_key() {
    for (case, keys, stored, latest, expected, loads) in [
        ("a shared record goes to the first key with both reasons", vec!["b", "a"],
            vec![("a", missing(&[("shared", "unreadable key")])),
                ("b", missing(&[("own", "unreadable outcome"), ("shared", "unknown outcome")]))],
            None, vec![("a", None, "unknown outcome; unreadable key"), ("b", None, "unreadable outcome")], 1),
        ("the keyless key comes after z", vec!["", "z"],
            vec![("", missing(&[("shared", "unreadable key")])), ("z", missing(&[("shared", "unreadable key")]))],
            None, vec![("", None, ""), ("z", None, "unreadable key")], 1),
        ("a registration joins its record under an earlier key", vec!["a", "b"],
            vec![("a", missing(&[("shared", "unknown outcome")])), ("b", missing(&[("shared", "unknown outcome")]))],
            Some("b"), vec![("a", None, "unknown outcome; unreadable inputs"), ("b", None, "")], 1),
        ("a repeated key keeps its one answer", vec!["k", "k"], vec![("k", missing(&[("keyless", "unreadable key")]))],
            Some("k"), vec![("k", None, "unreadable inputs; unreadable key")], 1),
        ("a damaged newest output", vec!["k"], vec![("k", read(&[(10, "old", "pass"), (20, "damaged", "error")]))],
            Some("k"), vec![("k", None, "not text; unreadable inputs")], 1),
        ("the newest kept result, no registrations read", vec!["k", "unstored"],
            vec![("k", read(&[(10, "old", "pass"), (20, "new", "error")]))],
            Some("k"), vec![("k", Some(("new", "error")), ""), ("unstored", None, "")], 0),
    ] {
        let observations = stored.into_iter().map(|(key, seen)| (("t".into(), key.into()), seen)).collect();
        let loaded = Cell::new(0);
        let actual = test_answers("t", keys, &observations,
            |id| if id == "damaged" { Err("not text".into()) } else { Ok(Some("ran".into())) },
            |id| Ok(Some(StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time: At(20), outcome: StoredOutcome::Skip,
            })),
            || {
                loaded.set(loaded.get() + 1);
                let mut regs = Registrations::default();
                if let Some(key) = latest {
                    regs.latest_key.insert("t".into(), Newest::Unusable(key.into()));
                    regs.missing.insert("t".into(), [(key.into(), "unreadable inputs".into())].into());
                }
                Ok(regs)
            });
        let expected = expected.into_iter().map(|(key, newest, why): (&str, Option<(&str, &str)>, &str)| {
            (key.to_string(), (newest.map(|(id, outcome)| (id.to_string(), outcome.to_string())), why.to_string()))
        }).collect::<BTreeMap<_, _>>();
        assert_eq!(actual, Ok(expected), "{case}");
        assert_eq!(loaded.get(), loads, "{case}");
    }
}
