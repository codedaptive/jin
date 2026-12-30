// codechi:test zut
use super::unread_records;
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded, Unusable};
use std::collections::HashMap;

#[test]
fn missing_records_in_key_then_newest_first_order() {
    let pair = |id: &str, why: &str| (id.to_owned(), why.to_owned());
    let error = |id: &str, time| Observation {
        id: id.into(), outcome: "error".into(), time: RecordTime::At(time), cjin: None, reason: None, duration_ms: None,
    };
    let fail = |id: &str, time| Observation { outcome: "fail".into(), ..error(id, time) };
    let damaged = |id: &str, why: &str, time| Recorded::Damaged(DamagedRecord {
        id: id.into(), time: RecordTime::At(time), reason: why.into(),
    });
    let missing = |pairs: &[(&str, &str)]| -> Vec<Recorded> {
        (1..).zip(pairs).map(|(time, &(id, why))| damaged(id, why, time)).collect()
    };
    let read = |rows: Vec<Observation>| -> Vec<Recorded> { rows.into_iter().map(Recorded::Read).collect() };
    let a = pair("test", "a");
    let z = pair("test", "z");
    let keyless = [pair("6", "old"), pair("7", "new"), pair("4", "bad")];
    for (observations, extra, expected) in [
        (HashMap::from([(a.clone(), missing(&[("1", "old"), ("2", "new")]))]), None,
            Ok(vec![pair("2", "new"), pair("1", "old")])),
        (HashMap::from([(z.clone(), missing(&[("1", "bad"), ("3", "lost")])),
            (a.clone(), missing(&[("3", "lost")]))]), None, Ok(vec![pair("3", "lost"), pair("1", "bad")])),
        (HashMap::from([(a.clone(), read(Vec::new())), (z.clone(), missing(&[("4", "bad")])),
            (pair("other", "z"), missing(&[("5", "lost")]))]), None, Ok(vec![pair("4", "bad")])),
        (HashMap::from([(a.clone(), read(vec![error("1", 1), Observation {
            id: "ok".into(), outcome: "pass".into(), time: RecordTime::At(2), cjin: None, reason: None, duration_ms: None,
        }]))]), None, Ok(vec![pair("1", "no output")])),
        (HashMap::from([(a.clone(), read(vec![error("1", 1), error("ok", 2)]))]), None,
            Ok(vec![pair("1", "no output")])),
        (HashMap::from([(a.clone(), vec![Recorded::Read(error("1", 1)), Recorded::Read(error("2", 2)), damaged("3", "lost", 3)]),
            (z.clone(), missing(&[("4", "bad")]))]), None,
            Ok(vec![pair("3", "lost"), pair("2", "no output"), pair("1", "no output"), pair("4", "bad")])),
        (HashMap::from([(z, missing(&[("4", "bad")]))]), Some(keyless.as_slice()),
            Ok(vec![pair("4", "bad"), pair("7", "new"), pair("6", "old")])),
        (HashMap::new(), None, Ok(vec![])),
        (HashMap::from([(a.clone(), read(vec![fail("1", 1), fail("ok", 2)]))]), None,
            Ok(vec![pair("1", "no output")])),
        (HashMap::from([(a.clone(), read(vec![Observation { outcome: "pass".into(), ..error("damaged", 1) }]))]), None,
            Ok(vec![pair("damaged", "its output cannot be decoded")])),
        (HashMap::from([(a.clone(), read(vec![Observation { outcome: "skipped".into(), ..error("damaged", 1) }]))]), None,
            Ok(vec![pair("damaged", "its output cannot be decoded")])),
        (HashMap::from([(a.clone(), read(vec![fail("broken", 1)]))]), None,
            Err("store unusable for this call: deadline".into())),
        (HashMap::from([(a, read(vec![error("broken", 1)]))]), None,
            Err("store unusable for this call: deadline".into())),
    ] {
        let found = unread_records("test", &observations, extra, &|id| match id {
            "ok" => Ok(None),
            "broken" => Err(Unusable::new("deadline").into()),
            "damaged" => Err("its output cannot be decoded".into()),
            _ => Err("no output".into()),
        });
        assert_eq!(found, expected, "{observations:?} {extra:?}");
    }
}
