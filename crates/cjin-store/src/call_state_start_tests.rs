// codechi:test zut
use crate::{CallKind, CallStart, CallState};

#[test]
fn start_of_each_state() {
    let start = |pid, started_ms| CallStart { pid, started_ms, folder: "/work".into(), commit: None, kind: CallKind::Prove };
    for (name, state, expected) in [
        ("untagged", CallState::Untagged, None),
        ("tagged", CallState::Tagged(start(42, 1_700)), Some((42, 1_700))),
        ("open", CallState::Open(start(43, 1_800), 9), Some((43, 1_800))),
        ("aged out", CallState::AgedOut(start(44, 1_900), 9), Some((44, 1_900))),
    ] {
        assert_eq!(state.start().map(|found| (found.pid, found.started_ms)), expected, "{name}");
    }
}
