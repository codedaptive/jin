// codechi:test zut
use super::live_reads::live_reads;
use cjin_store::{DamagedRecord, Observation, RecordTime::{At, Unreadable}, Recorded};

#[test]
fn newer_reads_survive_the_newest_damage() {
    let read = |id: &str, time| Recorded::Read(Observation {
        time, id: id.into(), outcome: "fail".into(), cjin: None, reason: None, duration_ms: None,
    });
    let damage = |time| Recorded::Damaged(DamagedRecord {
        time, id: "damaged".into(), reason: "unknown outcome".into(),
    });
    for (case, history, expected) in [
        ("no damage", vec![read("old", At(5)), read("newer", At(20))], Some(vec!["old", "newer"])),
        ("older damage", vec![read("old", At(5)), damage(At(10)), read("newer", At(20)), read("latest", At(30))],
            Some(vec!["newer", "latest"])),
        ("tied damage", vec![damage(At(10)), read("tied", At(10))], None),
        ("unreadable damage time", vec![read("newer", At(20)), damage(Unreadable)], None),
        ("only damage", vec![damage(At(10))], None),
        ("empty history", vec![], Some(vec![])),
    ] {
        let live = live_reads(&history);
        let ids = live.map(|reads| reads.into_iter().map(|read| read.id.as_str()).collect::<Vec<_>>());
        assert_eq!(ids, expected, "{case}");
    }
}
