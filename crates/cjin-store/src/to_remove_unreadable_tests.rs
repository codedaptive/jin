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
