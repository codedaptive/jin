// codechi:test zut
use super::*;
use cjin_rows::Reason;
use cjin_store::{Observation, UNREADABLE_INPUTS};

#[test]
fn active_records_keep_their_own_damage_when_inputs_are_lost() {
    let mut state = State::default();
    let key: Key = ("t".into(), "k".into());
    let obs = |id: &str, time| Observation {
        time: RecordTime::At(time), id: id.into(), outcome: "fail".into(), cjin: None, reason: Some(Reason::Exit(3)), duration_ms: None,
    };
    for run in [
        (obs("bad", 2), false, String::new(), None, 2),
        (obs("gone", 3), true, String::new(), None, 3),
        (obs("first", 1), false, String::new(), None, 1),
    ] {
        state.add_run(key.clone(), run);
    }
    state.unreadable.insert("bad".into(), "bad reason".into());
    state.unreadable.insert("gone".into(), "bad reason".into());
    for (lost, first) in [
        (false, Recorded::Read(obs("first", 1))),
        (true, Recorded::Damaged(DamagedRecord {
            time: RecordTime::At(1), id: "first".into(), reason: UNREADABLE_INPUTS.into(),
        })),
    ] {
        if lost {
            state.lost.insert(key.clone());
        }
        let records = Memory::observations_where(&state, &["t".into()], &Default::default());
        assert_eq!(records[&key], [first, Recorded::Damaged(DamagedRecord {
            time: RecordTime::At(2), id: "bad".into(), reason: "bad reason".into(),
        })], "lost={lost}");
    }
}
