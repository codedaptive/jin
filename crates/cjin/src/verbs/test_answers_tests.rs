// codechi:test zut
use super::test_answers::test_answers;
use cjin_rows::Reason;
use cjin_store::{DamagedRecord, Newest, Observation, RecordTime, RecordTime::{At, Unreadable}, Recorded, Registrations, StoredObservation, StoredOutcome};
use std::cell::Cell;
use std::collections::BTreeMap;

fn missing(unread: &[(&str, &str)]) -> Vec<Recorded> {
    unread.iter().map(|(id, reason)| Recorded::Damaged(DamagedRecord {
        time: if *id == "untimed" { Unreadable } else { At(20) }, id: id.to_string(), reason: reason.to_string(),
    })).collect()
}

fn read(rows: &[(i64, &str, &str)]) -> Vec<Recorded> {
    rows.iter().map(|(time, id, outcome)| Recorded::Read(Observation {
        time: At(*time), id: id.to_string(), outcome: outcome.to_string(), cjin: None, reason: Some(Reason::Exit(3)), duration_ms: None,
    })).collect()
}

#[test]
fn each_key_is_answered_once_and_each_record_named_under_the_first_key() {
    for (case, keys, stored, latest, keyless, expected) in [
        ("a shared record goes to the first key with both reasons", vec!["b", "a"],
            vec![("a", missing(&[("shared", "unreadable key")])),
                ("b", missing(&[("own", "unreadable outcome"), ("shared", "unknown outcome")]))],
            None, vec![], vec![("a", Some((At(20), "", "none", None)), "unknown outcome; unreadable key"), ("b", Some((At(20), "", "none", None)), "unreadable outcome")]),
        ("the keyless key comes after z", vec!["", "z"],
            vec![("", missing(&[("shared", "unreadable key")])), ("z", missing(&[("shared", "unreadable key")]))],
            None, vec![], vec![("", Some((At(20), "", "none", None)), ""), ("z", Some((At(20), "", "none", None)), "unreadable key")]),
        ("a registration joins its record under an earlier key", vec!["a", "b"],
            vec![("a", missing(&[("shared", "unknown outcome")])), ("b", missing(&[("shared", "unknown outcome")]))],
            Some("b"), vec![], vec![("a", Some((At(20), "", "none", None)), "unknown outcome; unreadable inputs"), ("b", Some((At(20), "", "none", None)), "")]),
        ("a repeated key keeps its one answer", vec!["k", "k"], vec![("k", missing(&[("keyless", "unreadable key")]))],
            Some("k"), vec![], vec![("k", Some((At(20), "", "none", None)), "unreadable inputs; unreadable key")]),
        ("older damaged record is passed over", vec!["k"],
            vec![("k", vec![Recorded::Damaged(DamagedRecord { time: At(10), id: "old".into(), reason: "unknown outcome".into() }),
                read(&[(20, "new", "fail")]).remove(0)])],
            None, vec![], vec![("k", Some((At(20), "new", "fail", Some(3))), "")]),
        ("a damaged newest output names the older damaged record too", vec!["k"],
            vec![("k", vec![Recorded::Damaged(DamagedRecord { time: At(10), id: "old".into(), reason: "unknown outcome".into() }),
                read(&[(20, "damaged", "error")]).remove(0)])],
            None, vec![], vec![("k", Some((At(20), "", "none", None)), "not text; unknown outcome")]),
        ("a damaged newest output", vec!["k"], vec![("k", read(&[(10, "old", "pass"), (20, "damaged", "error")]))],
            Some("k"), vec![], vec![("k", Some((At(20), "", "none", None)), "not text; unreadable inputs")]),
        ("a missing record has an unreadable time", vec!["k"],
            vec![("k", missing(&[("untimed", "unknown outcome")]))],
            None, vec![], vec![("k", Some((Unreadable, "", "none", None)), "")]),
        ("a pass and a newer error of one key are disputed", vec!["k", "unstored"],
            vec![("k", read(&[(10, "old", "pass"), (20, "new", "error")]))],
            Some("k"), vec![], vec![("k", Some((At(20), "new", "disputed", Some(3))), "unreadable inputs"), ("unstored", None, "")]),
        ("a newer skip replaces an older pass", vec!["k"],
            vec![("k", read(&[(10, "old", "pass"), (20, "skip", "skipped")]))],
            None, vec![], vec![("k", Some((At(20), "skip", "skipped", None)), "")]),
        ("a newer skip carries a lost registration reason", vec!["k"],
            vec![("k", read(&[(10, "old", "pass"), (20, "skip", "skipped")]))],
            Some("k"), vec![], vec![("k", Some((At(20), "skip", "skipped", None)), "unreadable inputs")]),
        ("a kept result names its older damaged output", vec!["k"],
            vec![("k", read(&[(10, "damaged", "error"), (20, "new", "pass")]))],
            Some("k"), vec![], vec![("k", Some((At(20), "new", "pass", Some(3))), "not text; unreadable inputs")]),
        ("an unreached first key owns a shared record", vec!["b"],
            vec![("a", missing(&[("shared", "unknown outcome")])), ("b", missing(&[("shared", "unknown outcome")]))],
            Some("b"), vec![], vec![("a", Some((At(20), "", "none", None)), "unknown outcome; unreadable inputs"), ("b", Some((At(20), "", "none", None)), "")]),
        ("keyless registration records join keyless observations", vec!["k"],
            vec![("", missing(&[("other", "unknown outcome")]))], None,
            vec![("keyless", "unreadable key")], vec![("", Some((At(20), "", "none", None)), "unreadable key; unknown outcome"), ("k", None, "")]),
        ("a keyless registration joins its newest record under the first key", vec!["a", ""],
            vec![("a", missing(&[("shared", "unknown outcome")])), ("", read(&[(10, "old", "pass")]))],
            Some(""), vec![("shared", "unknown outcome")],
            vec![("", Some((At(10), "old", "pass", Some(3))), ""), ("a", Some((At(20), "", "none", None)), "unknown outcome; unreadable inputs")]),
        ("keyless registration creates a key", vec!["k"], vec![], None,
            vec![("keyless", "unreadable key")], vec![("", None, "unreadable key"), ("k", None, "")]),
        ("a missing registration key is answered", vec!["k"], vec![], Some("lost"), vec![],
            vec![("k", None, ""), ("lost", None, "unreadable inputs")]),
    ] {
        let observations = stored.into_iter().map(|(key, seen)| (("t".into(), key.into()), seen)).collect();
        let loaded = Cell::new(0);
        let actual = test_answers("t", keys, &observations,
            |id| if id == "damaged" { Err("not text".into()) } else { Ok(Some("ran".into())) },
            |id| Ok((id != "untimed").then(|| StoredObservation {
                id: id.into(), test: "t".into(), key: "k".into(), time: At(20), outcome: StoredOutcome::Skip, reason: None,
            })),
            || {
                loaded.set(loaded.get() + 1);
                let mut regs = Registrations::default();
                if let Some(key) = latest {
                    regs.latest_key.insert("t".into(), Newest::Unusable(key.into()));
                    regs.missing.insert("t".into(), [(key.into(), "unreadable inputs".into())].into());
                }
                if !keyless.is_empty() {
                    regs.unread.insert("t".into(), keyless.into_iter().map(|(id, reason)| (id.into(), reason.into())).collect());
                }
                Ok(regs)
            });
        let expected = expected.into_iter().map(|(key, newest, why): (&str, Option<(RecordTime, &str, &str, Option<i32>)>, &str)| {
            (key.to_string(), (newest.map(|(time, id, outcome, code)| (time, id.to_string(), outcome.to_string(), code.map(Reason::Exit))), why.to_string()))
        }).collect::<BTreeMap<_, _>>();
        assert_eq!(actual, Ok(expected), "{case}");
        assert_eq!(loaded.get(), 1, "{case}");
    }
}
