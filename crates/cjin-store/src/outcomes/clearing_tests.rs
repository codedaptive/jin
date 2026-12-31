// codechi:test zut
use crate::{clearing, DamagedRecord, Observation, RecordTime, Recorded, Unusable};

#[test]
fn clearing_checks_every_read_record_and_no_damaged_one() {
    let record = |id: &str, time, outcome: &str| Recorded::Read(Observation {
        id: id.into(), time: RecordTime::At(time), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None,
    });
    let damaged = Recorded::Damaged(DamagedRecord {
        time: RecordTime::At(2), id: "damaged".into(), reason: "unknown outcome".into(),
    });
    let seen = [record("first", 1, "skipped"), damaged, record("second", 3, "pass"), record("last", 4, "error")];
    let failure = Unusable::new("read failed").to_string();
    for (lost, first, expected) in [
        (false, Ok(Some(String::new())), Ok(vec!["first", "second"])),
        (true, Ok(Some(String::new())), Ok(vec![])),
        (false, Err(failure.clone()), Err(failure)),
    ] {
        let result = clearing(&seen, lost, |id| match id {
            "damaged" => panic!("undecodable record"),
            "last" => Err("damaged".into()),
            "second" => Ok(None),
            _ => first.clone(),
        });
        assert_eq!(result.map(|rows| rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>()), expected);
    }
}
