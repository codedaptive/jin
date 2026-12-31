// codechi:test zut
use super::{key_time, Key, State};
use cjin_store::{Observation, RecordTime::At};

#[test]
fn ranks_indexed_key_by_standing_runs() {
    let id: Key = ("a".into(), "k".into());
    for (runs, expected) in [
        (vec![], None),
        (vec![(1, false), (3, true)], Some(At(1))),
        (vec![(1, true), (3, true)], None),
        (vec![(2, false), (1, false)], Some(At(2))),
    ] {
        let mut state = State::default();
        state.index.insert(id.clone(), (Some(42), 3));
        for &(time, forgotten) in &runs {
            let obs = Observation { time: At(time), id: time.to_string(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None };
            state.add_run(id.clone(), (obs, forgotten, String::new(), None, time));
        }
        assert_eq!(key_time(&state, &id), expected, "{runs:?}");
    }
}
