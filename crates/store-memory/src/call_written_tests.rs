// codechi:test zut
use super::{CallState, Held, State};
use cjin_store::{CallKind, CallStart};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn first_write_records_an_empty_commit_as_absent() {
    let mut state = State::default();
    let mut tag = CallState::Tagged(CallStart {
        pid: 9, started_ms: 5, folder: "/work".into(), commit: Some(String::new()), kind: CallKind::Prove,
    });
    state.call_written(&mut tag, Held::default(), UNIX_EPOCH);
    assert_eq!(state.calls[&(5, 9, 1)].0.commit, None);
}

#[test]
fn call_written_refreshes_at_the_hour_but_never_after_it() {
    let start = CallStart {
        pid: 9, started_ms: 5, folder: "/work".into(), commit: Some("head".into()), kind: CallKind::Init,
    };
    let mut tag = CallState::Tagged(start.clone());
    let mut state = State::default();
    let saved = Held {
        results: vec!["result".into()], receipts: vec!["receipt".into()], listings: vec![("src".into(), "k".into())],
    };
    state.call_written(&mut tag, saved.clone(), UNIX_EPOCH);
    state.call_written(&mut tag, saved.clone(), UNIX_EPOCH + Duration::from_secs(3600));
    assert_eq!(state.call_holds[&1], ("1970-01-01T01:00:00Z".into(), saved.clone()));
    state.call_written(&mut tag, Held::default(), UNIX_EPOCH + Duration::from_secs(7200));
    assert_eq!(state.calls[&(5, 9, 1)], (start.clone(), "1970-01-01T02:00:00Z".into()));
    state.call_written(&mut tag, saved, UNIX_EPOCH + Duration::from_secs(10801));
    assert_eq!(tag, CallState::AgedOut(start, 1));
    assert!(state.call_holds.is_empty());
    assert_eq!(state.calls[&(5, 9, 1)].1, "1970-01-01T02:00:00Z");
}
