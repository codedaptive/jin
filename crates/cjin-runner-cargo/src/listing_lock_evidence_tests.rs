// codechi:test zut
use super::listing_lock_evidence;
use cjin_execution::OwnWrite;
use cjin_rows::RunEvidence;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

fn traced() -> RunEvidence {
    RunEvidence {
        created: ["/repo/ws/made".into()].into(),
        removed: ["/repo/ws/gone".into()].into(),
        renamed: [("/repo/ws/from".into(), "/repo/ws/to".into())].into(),
        unresolved: ["/repo/ws/Cargo.lock".into()].into(),
    }
}

#[test]
fn listing_lock_evidence_adds_only_the_recorded_lock_of_the_known_workspace() {
    let lock = |path: &str| RunEvidence { created: [PathBuf::from(path)].into(), ..Default::default() };
    let mut traced_with_lock = traced();
    traced_with_lock.created.insert("/repo/ws/Cargo.lock".into());
    let cases = [
        ("no trace", Some("/repo/ws"), Some("ws/Cargo.lock"), None, Some(lock("/repo/ws/Cargo.lock"))),
        ("top workspace", Some("/repo"), Some("Cargo.lock"), None, Some(lock("/repo/Cargo.lock"))),
        ("outside top", Some("/other"), Some("other/Cargo.lock"), None, Some(lock("/other/Cargo.lock"))),
        ("trace kept", Some("/repo/ws"), Some("ws/Cargo.lock"), Some(traced()), Some(traced_with_lock)),
        ("none recorded", Some("/repo/ws"), None, None, None),
        ("another workspace", Some("/repo/ws"), Some("other/Cargo.lock"), Some(traced()), Some(traced())),
        ("workspace not known", None, Some("ws/Cargo.lock"), None, None),
    ];
    for (case, workspace, recorded, given, expected) in cases {
        let write = OwnWrite { hash: "hash".into(), mode: 0o644, ended: SystemTime::UNIX_EPOCH };
        let locks: BTreeMap<String, OwnWrite> = recorded.map(|name| (name.to_owned(), write)).into_iter().collect();
        let given = given.map(Arc::new);
        let held = given.clone();
        let found = listing_lock_evidence(Path::new("/repo"), workspace.map(Path::new), &locks, given);
        assert_eq!(found.as_deref(), expected.as_ref(), "{case}");
        if case == "trace kept" {
            assert_eq!(held.as_deref(), Some(&traced()), "{case}");
        }
    }
}
