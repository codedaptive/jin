// codechi:test zut
use super::newest_reads::newest_reads;
use cjin_store::{DamagedRecord, Observation, RecordTime::{At, Unreadable}, Recorded};

#[test]
fn newer_readable_rows_survive_the_newest_damage() {
    let read = |id: &str, time| Observation {
        time, id: id.into(), outcome: "fail".into(), cjin: None, reason: None,
    };
    let damage = |time| Recorded::Damaged(DamagedRecord {
        time, id: "damaged".into(), reason: "unknown outcome".into(),
    });
    let old = read("old", At(5));
    let tied = read("tied", At(10));
    let newer = read("newer", At(20));
    let latest = read("latest", At(30));
    for (case, history, readable, expected) in [
        ("no damage", vec![Recorded::Read(old.clone()), Recorded::Read(newer.clone())],
            vec![old.clone(), newer.clone()], Some(vec![old.clone(), newer.clone()])),
        ("older damage", vec![Recorded::Read(old.clone()), damage(At(10)), Recorded::Read(newer.clone()), Recorded::Read(latest.clone())],
            vec![old.clone(), newer.clone(), latest.clone()], Some(vec![newer.clone(), latest.clone()])),
        ("tied damage", vec![damage(At(10)), Recorded::Read(tied.clone())], vec![tied.clone()], None),
        ("unreadable damage time", vec![Recorded::Read(newer.clone()), damage(Unreadable)], vec![newer.clone()], None),
        ("only damage", vec![damage(At(10))], vec![], None),
        ("empty history", vec![], vec![], Some(vec![])),
    ] {
        assert_eq!(newest_reads(&history, readable), expected, "{case}");
    }
}
