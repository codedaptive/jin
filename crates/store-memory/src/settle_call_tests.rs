// codechi:test zut
use super::{CallStart, Held, Holder, State};
use crate::CallKind;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn settle_call_uses_own_holds_unless_overridden_and_only_while_fresh() {
    let start = CallStart {
        pid: 9, started_ms: 5, folder: "/work".into(), commit: Some("head".into()), kind: CallKind::Prove,
    };
    let own = Holder {
        folder: "/work".into(), commit: Some("head".into()), results: vec!["result".into()],
        receipts: vec!["receipt".into()], listings: vec![("src".into(), "k".into())],
    };
    let other = Holder {
        folder: "/other".into(), commit: None, results: vec!["other".into()], receipts: vec![], listings: vec![],
    };
    for (seconds, explicit, folders, commits) in [
        (3600, None, vec![(&own.folder, &own)], vec![("head", &own)]),
        (3600, Some(&other), vec![(&other.folder, &other)], vec![]),
        (3601, None, vec![], vec![]), (3601, Some(&other), vec![], vec![]),
    ] {
        let mut state = State::default();
        state.call_holds.insert(7, ("1970-01-01T00:00:00Z".into(), Held {
            results: vec!["result".into()], receipts: vec!["receipt".into()], listings: vec![("src".into(), "k".into())],
        }));
        state.settle_call((5, 9, 7), &start, explicit, UNIX_EPOCH + Duration::from_secs(seconds));
        assert_eq!(
            state.folders.iter().map(|(k, (_, h))| (k, h.as_ref())).collect::<Vec<_>>(),
            folders, "{seconds} {explicit:?}",
        );
        assert_eq!(
            state.commits.iter().map(|(k, (_, h))| (k.as_str(), h.as_ref())).collect::<Vec<_>>(),
            commits, "{seconds} {explicit:?}",
        );
    }
}
