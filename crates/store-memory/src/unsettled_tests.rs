// codechi:test zut
use super::{unsettled, State};
use cjin_store::{Observation, RecordTime};

#[test]
fn only_readable_skip_text_settles_an_error() {
    let mut state = State::default();
    for (id, outcome) in [("test-readable", "error"), ("test-damaged", "error"), ("test-damaged-skip", "skipped"),
        ("other-damaged", "error"), ("tesu-x", "error")] {
        let obs = Observation { time: RecordTime::At(1), id: id.into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None };
        let run = (obs, false, "the runner did not run exactly one test: 1 skipped".into(), None, 1);
        state.add_run((id.into(), "code".into()), run);
    }
    state.unreadable.insert("test-damaged".into(), "bad reason".into());
    state.unreadable.insert("test-damaged-skip".into(), "bad reason".into());
    state.unreadable.insert("other-damaged".into(), "bad reason".into());
    state.unreadable.insert("tesu-x".into(), "bad reason".into());
    for prefixes in [vec!["test-".into()], vec!["test-".into(), "test-d".into()]] {
        assert_eq!(unsettled(&state, &prefixes, &Default::default()), ["test-damaged".into(), "test-damaged-skip".into()].into());
    }
}
