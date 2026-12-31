// codechi:test zut
use crate::{next_call, CallKind, CallStart, CallState, CallWrite};

#[test]
fn next_call_opens_or_renews_only_on_a_write() {
    let start = CallStart { pid: 42, started_ms: 1_700, folder: "/work".into(), commit: None, kind: CallKind::Prove };
    let rows = [
        (CallState::Untagged, false, CallWrite::Nothing),
        (CallState::Untagged, true, CallWrite::Nothing),
        (CallState::Tagged(start.clone()), false, CallWrite::Nothing),
        (CallState::Tagged(start.clone()), true, CallWrite::Open(&start)),
        (CallState::Open(start.clone(), 7), false, CallWrite::Nothing),
        (CallState::Open(start.clone(), 7), true, CallWrite::Renew(&start, 7)),
        (CallState::AgedOut(start.clone(), 7), false, CallWrite::Nothing),
        (CallState::AgedOut(start.clone(), 7), true, CallWrite::Nothing),
    ];
    let wrong: Vec<_> = rows.iter()
        .filter(|(state, wrote, expected)| next_call(state, *wrote) != *expected)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
