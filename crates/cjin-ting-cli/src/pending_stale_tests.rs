// codechi:test zut
use crate::pending_stale::pending_stale as classify_pending;
use cjin_ting::NotReady::Stale;
use serde_json::json;

#[test]
fn pending_stale() {
    let stale = Some((
        Stale("pending changes: 1 added, 2 modified, 3 removed".into()),
        vec!["pendingChanges.added 1".into(), "pendingChanges.modified 2".into(), "pendingChanges.removed 3".into()],
    ));
    let mut failures = Vec::new();
    for (pending, late, expected) in [
        (json!({"added":1,"modified":2,"removed":3}), vec![], stale.clone()),
        (json!({"added":0,"modified":0,"removed":0}), vec![], None),
        (json!({"added":1,"modified":2}), vec![], None),
        (json!({"added":-1,"modified":2,"removed":3}), vec![], None),
        (json!({"added":"1","modified":2,"removed":3}), vec![], None),
        (json!({"added":1,"modified":2,"removed":3}), vec!["pendingChanges"], None),
        (json!({"added":1,"modified":2,"removed":3}), vec!["state"], stale),
    ] {
        let actual = classify_pending(&json!({"pendingChanges": pending}), &late);
        if actual != expected {
            failures.push(format!("{pending}, late {late:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
