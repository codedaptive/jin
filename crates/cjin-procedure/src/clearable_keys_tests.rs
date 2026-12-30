// codechi:test zut
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded, Unusable};
use std::collections::{BTreeSet, HashMap};

#[test]
fn clearable_keys_selects_errors_and_disputes_for_the_test() {
    let read = |outcomes: &[&str]| (0..).zip(outcomes).map(|(i, outcome)| Recorded::Read(Observation {
        time: RecordTime::At(i), id: format!("record-{i}"), outcome: (*outcome).into(), cjin: None, reason: None, duration_ms: None,
    })).collect::<Vec<_>>();
    let mut damaged = read(&["error"]);
    damaged.push(Recorded::Damaged(DamagedRecord {
        id: "record-1".into(), time: RecordTime::At(1), reason: "cannot decode".into(),
    }));
    let many = ["k8", "k7", "k6", "k5", "k4", "k3", "k2", "k1"].into_iter()
        .map(|key| ("test", key, read(&["error"]))).collect();
    let lost = BTreeSet::from(["k1".to_string()]);
    let other_lost = BTreeSet::from(["k2".to_string()]);
    let unusable = Unusable::new("x").to_string();
    let cases = [
        ("pass", vec![("test", "k1", read(&["pass"]))], None, Ok(()), Ok(vec![])),
        ("fail", vec![("test", "k1", read(&["fail"]))], None, Ok(()), Ok(vec![])),
        ("dispute", vec![("test", "k1", read(&["pass", "error"]))], None, Ok(()), Ok(vec!["k1"])),
        ("newer skip keeps the failure", vec![("test", "k1", read(&["pass", "error", "fail", "skipped"]))], None, Ok(()), Ok(vec![])),
        ("newer skip keeps the error", vec![("test", "k1", read(&["pass", "error", "skipped"]))], None, Ok(()), Ok(vec!["k1"])),
        ("only a skip", vec![("test", "k1", read(&["skipped"]))], None, Ok(()), Ok(vec![])),
        ("mixed tests", vec![("test", "k1", read(&["error"])), ("test", "k2", read(&["pass"])),
            ("other", "k3", read(&["error"]))], None, Ok(()), Ok(vec!["k1"])),
        ("sorted", many, None, Ok(()), Ok(vec!["k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8"])),
        ("unreadable output", vec![("test", "k1", read(&["error"]))], None, Err("output file gone".into()), Ok(vec![])),
        ("unreadable newest output", vec![("test", "k1", read(&["error", "pass"]))], None, Ok(()), Ok(vec!["k1"])),
        ("older readable error", vec![("test", "k1", damaged.clone())], None, Ok(()), Ok(vec!["k1"])),
        ("missing inputs", vec![("test", "k1", read(&["error"]))], Some(&lost), Ok(()), Ok(vec![])),
        ("missing answer, inputs readable", vec![("test", "k1", damaged.clone())], Some(&other_lost), Ok(()), Ok(vec!["k1"])),
        ("keyless", vec![("test", "", damaged)], None, Ok(()), Ok(vec![])),
        ("unusable output", vec![("test", "k1", read(&["error"]))], None, Err(unusable.clone()), Err(unusable)),
    ];
    for (label, entries, reasons, output, expected) in cases {
        let observations: HashMap<_, _> = entries.into_iter().map(|(test, key, seen)| {
            ((test.to_string(), key.to_string()), seen)
        }).collect();
        let actual = crate::clearable_keys("test", &observations, reasons, &|id| {
            if label == "unreadable newest output" && id == "record-1" {
                Err("its output cannot be decoded".into())
            } else {
                output.clone().map(|()| Some("plain text".into()))
            }
        });
        assert_eq!(actual, expected.map(|keys| keys.into_iter().map(String::from).collect()), "{label}");
        println!("{label}: passed");
    }
}
