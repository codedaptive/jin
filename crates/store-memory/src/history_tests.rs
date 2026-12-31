// codechi:test zut
use crate::{CallKind, CallStart, Finding, History, Memory, PendingTests};

#[test]
fn a_clone_shares_the_tag_but_a_reopened_handle_does_not() {
    let store = Memory::default();
    let clone = store.clone();
    let start = CallStart {
        pid: 1, started_ms: 2, folder: "/work".into(), commit: None, kind: CallKind::Forget,
    };
    store.start_call(&start).unwrap();
    let other = store.reopen();
    assert_eq!(other.start_call(&start), Ok(()));
    assert_eq!(clone.start_call(&start), Err("start_call: this handle already carries a call".into()));
    clone.close_call(None).unwrap();
    assert_eq!(store.start_call(&start), Ok(()));
}

#[test]
fn save_pending() {
    for reason in ["first", "second"] {
        let store = Memory::default();
        store.save_pending("t", "first", &[]).unwrap();
        store.0.lock().unwrap().pending.get_mut("t").unwrap().2 = (1, 1);
        store.start_call(&CallStart {
            pid: 7, started_ms: 70, folder: "/work".into(), commit: None, kind: CallKind::Prove,
        }).unwrap();
        store.save_pending("t", reason, &[]).unwrap();
        assert_eq!(store.unclosed_calls().unwrap().len(), 1, "{reason}");
        let expected = PendingTests::from([("t".to_string(), (reason.to_string(), vec![]))]);
        assert_eq!(store.pending_of(&["t".into()]).unwrap(), expected, "{reason}");
        let (ms, seq) = store.0.lock().unwrap().pending["t"].2;
        assert!(ms > 1, "{reason}");
        assert_eq!(seq, 2, "{reason}");
    }
}

#[test]
fn findings() {
    let tests = ["t".to_string()];
    for (name, saves, expected) in [
        (
            "a repeated feedback lists after a pending saved between",
            vec!["slow", "pending", "slow"],
            vec!["pending", "slow"],
        ),
        ("a pending saved before a feedback lists first", vec!["pending", "slow"], vec!["pending", "slow"]),
        (
            "a repeated pending lists after a feedback saved between",
            vec!["pending", "slow", "pending"],
            vec!["slow", "pending"],
        ),
    ] {
        let store = Memory::default();
        for kind in saves {
            match kind {
                "pending" => store.save_pending("t", "why", &[]).unwrap(),
                _ => store.save_findings(&[Finding::Feedback { kind, tests: &tests, message: "why".into() }]).unwrap(),
            }
        }
        let expected: Vec<(String, String)> = expected.into_iter().map(|kind| (kind.into(), "why".into())).collect();
        assert_eq!(store.findings().unwrap(), expected, "{name}");
    }
}
