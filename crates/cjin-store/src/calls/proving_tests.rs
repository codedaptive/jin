// codechi:test zut
use crate::{proving, CallKind::{self, Forget, Init, Prove}, CallStart, CallState};

fn start(kind: CallKind) -> CallStart {
    CallStart { pid: 42, started_ms: 1_700, folder: "/work".into(), commit: None, kind }
}

#[test]
fn proving_is_only_an_open_prove_call() {
    let rows = [
        (CallState::Untagged, false),
        (CallState::Tagged(start(Prove)), false),
        (CallState::Tagged(start(Init)), false),
        (CallState::Tagged(start(Forget)), false),
        (CallState::Open(start(Prove), 7), true),
        (CallState::Open(start(Init), 7), false),
        (CallState::Open(start(Forget), 7), false),
        (CallState::AgedOut(start(Prove), 7), false),
        (CallState::AgedOut(start(Init), 7), false),
        (CallState::AgedOut(start(Forget), 7), false),
    ];
    let wrong: Vec<_> = rows.iter().filter(|(state, expected)| proving(state) != *expected).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
