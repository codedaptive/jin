// codechi:test zut
use super::any_live;
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded};

#[test]
fn a_key_is_live_while_one_of_its_records_is_not_gone() {
    let read = |id: &str| Recorded::Read(Observation {
        id: id.into(), outcome: "skipped".into(), time: RecordTime::At(1), cjin: None, reason: None, duration_ms: None,
    });
    let damaged = || Recorded::Damaged(DamagedRecord { id: "d".into(), time: RecordTime::At(2), reason: "bad".into() });
    for (case, observed, expected) in [
        ("no history", None, false),
        ("only gone", Some(vec![read("gone")]), false),
        ("one live", Some(vec![read("gone"), read("live")]), true),
        ("a damaged output", Some(vec![read("damaged")]), true),
        ("empty history", Some(vec![]), false),
        ("live readable", Some(vec![read("live"), damaged()]), true),
        ("damaged record with gone readable", Some(vec![read("gone"), damaged()]), true),
        ("only damaged", Some(vec![damaged()]), true),
    ] {
        let live = any_live(observed.as_deref(), |id| match id {
            "gone" => Ok(None),
            "damaged" => Err("no output".into()),
            _ => Ok(Some(String::new())),
        });
        assert_eq!(live, expected, "{case}");
        println!("{case}: passed");
    }
}
