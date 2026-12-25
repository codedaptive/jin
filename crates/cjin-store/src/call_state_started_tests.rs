// codechi:test zut
use crate::{CallKind, CallStart, CallState};

#[test]
fn started_ms_of_each_state() {
    let start = CallStart { pid: 42, started_ms: 1_700, folder: "/work".into(), commit: None, kind: CallKind::Prove };
    for (name, state, expected) in [
        ("untagged", CallState::Untagged, None),
        ("tagged", CallState::Tagged(start.clone()), Some(1_700)),
        ("open", CallState::Open(start.clone(), 9), Some(1_700)),
        ("aged out", CallState::AgedOut(start, 9), Some(1_700)),
    ] {
        assert_eq!(state.started_ms(), expected, "{name}");
    }
}
