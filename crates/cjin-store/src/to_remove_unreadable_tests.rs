// codechi:test zut
use super::*;

#[test]
fn unreadable_times_fill_the_newest_slots_and_readable_codes_below_are_judged() {
    let readable: Vec<String> = (0..=KEPT_CODES - 2).map(|n| format!("r{n}")).collect();
    for (case, unreadable, expected_ids, expected_keys, expected_emptied) in [
        ("two unreadable over readable", vec!["u1", "u2"], vec!["id-r0"], vec!["r0"], vec![]),
        ("one unreadable, older than a readable pass", vec!["u1"], vec![], vec![], vec![2]),
        ("three unreadable alone", vec!["u1", "u2", "u3"], vec![], vec![], vec![]),
    ] {
        let alone = unreadable.len() == 3;
        let mut codes: Vec<(String, RecordTime)> = unreadable.iter().map(|key| (key.to_string(), RecordTime::Unreadable)).collect();
        if !alone {
            codes.extend(readable.iter().zip(1..).map(|(key, n)| (key.clone(), RecordTime::At(n))));
        }
        let results: Vec<_> = codes.iter().zip(1..).map(|((key, _), n)| StoredResult {
            serial: n, id: format!("id-{key}"), key: key.clone(), outcome: "pass".into(), forgotten: false, made: None,
            time: RecordTime::At(n), unread: None,
        }).collect();
        let answer = to_remove(
            RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
            Standing { held: &BTreeSet::new(), live: &BTreeSet::new(), open: &BTreeSet::new() },
            |_| Ok::<_, std::convert::Infallible>(Ok(None)),
        ).unwrap();
        let ids: BTreeSet<i64> = expected_ids.into_iter().map(|id| results.iter().find(|row| row.id == id).unwrap().serial).collect();
        let keys: BTreeSet<String> = expected_keys.into_iter().map(String::from).collect();
        let emptied: BTreeSet<i64> = expected_emptied.into_iter().collect();
        assert_eq!(answer, (ids, keys, emptied), "{case}");
    }
}

#[test]
fn unknown_flag_pass_follows_its_known_failure_code() {
    let mut failures = Vec::new();
    for (case, u_time, extra_code, expected_removed) in [
        ("failure code kept", 5, false, BTreeSet::new()),
        ("failure code not kept", 8, true, BTreeSet::from([1, 2])),
    ] {
        let mut codes = vec![("a".into(), RecordTime::At(u_time.max(4))), ("b".into(), RecordTime::At(6))];
        let mut results: Vec<_> = [(1, "f", "a", "fail", 4, None),
            (2, "u", "a", "pass", u_time, Some(crate::UNREADABLE_FORGOTTEN)),
            (3, "b", "b", "pass", 6, None)].into_iter().map(|(serial, id, key, outcome, time, unread)| StoredResult {
                serial, id: id.into(), key: key.into(), outcome: outcome.into(), forgotten: false, made: None,
                time: RecordTime::At(time), unread: unread.map(String::from),
            }).collect();
        if extra_code {
            codes.push(("c".into(), RecordTime::At(9)));
            results.push(StoredResult { serial: 4, id: "c".into(), key: "c".into(), outcome: "pass".into(),
                forgotten: false, made: None, time: RecordTime::At(9), unread: None });
        }
        let (removed, _, _) = to_remove(
            RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
            Standing { held: &BTreeSet::new(), live: &BTreeSet::new(), open: &BTreeSet::new() },
            |_| Ok::<_, std::convert::Infallible>(Ok(None)),
        ).unwrap();
        if removed != expected_removed {
            failures.push(format!("{case}: got {removed:?}, expected {expected_removed:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn unknown_flag_failures_are_not_removed() {
    let codes = [("a".to_string(), RecordTime::At(1)), ("b".to_string(), RecordTime::At(4))];
    let results: Vec<_> = [(1, "u1"), (2, "u2")].into_iter().map(|(serial, id)| StoredResult {
        serial, id: id.into(), key: "a".into(), outcome: "fail".into(), forgotten: false,
        made: None, time: RecordTime::At(serial), unread: Some(crate::UNREADABLE_FORGOTTEN.into()),
    }).collect();
    let (removed, _, _) = to_remove(
        RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
        Standing { held: &BTreeSet::new(), live: &BTreeSet::new(), open: &BTreeSet::new() },
        |_| Ok::<_, std::convert::Infallible>(Ok(None)),
    ).unwrap();
    assert!(!removed.contains(&1), "u1 was removed");
    assert!(!removed.contains(&2), "u2 was removed");
}

#[test]
fn unreadable_cleared_flags_do_not_rank_codes() {
    let codes = [("a".to_string(), RecordTime::At(10)), ("b".to_string(), RecordTime::At(11)),
        ("c".to_string(), RecordTime::At(12)), ("d".to_string(), RecordTime::At(1)),
        ("e".to_string(), RecordTime::At(2))];
    let results: Vec<_> = codes[..3].iter().zip(1..).map(|((key, time), serial)| StoredResult {
        serial, id: format!("id-{key}"), key: key.clone(), outcome: "pass".into(), forgotten: false,
        made: None, time: *time, unread: Some(crate::UNREADABLE_FORGOTTEN.to_string()),
    }).collect();
    let held: BTreeSet<String> = results.iter().map(|r| r.id.clone()).collect();
    let answer = to_remove(
        RemovalJudge { kinds: &RunnerKinds::new(), current: &BTreeMap::new() }, "a", &codes, &results,
        Standing { held: &held, live: &BTreeSet::new(), open: &BTreeSet::new() },
        |_| Ok::<_, std::convert::Infallible>(Ok(None)),
    ).unwrap();
    assert_eq!(answer, (BTreeSet::new(), BTreeSet::new(), BTreeSet::new()));
}
