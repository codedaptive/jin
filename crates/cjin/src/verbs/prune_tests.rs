// codechi:test zut
use cjin_store::{Live, Prune};
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use crate::store_call::StoreCall;

#[test]
fn prune_context_stops_for_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, json) in [("text", false), ("json", true)] {
        assert_eq!(
            super::prune_context(unresolved(temp.path()), json, &StoreCall::saying(|_| panic!()), &mut Vec::new()),
            Err(unresolved_fault().into()), "{case}",
        );
    }
}

#[test]
fn prune_in_names_failed_open_rewrites_before_the_fault() {
    for json in [false, true] {
        let call = StoreCall::saying(|_| panic!("failed open must not say feedback"));
        let opened = Err(cjin_store::OpenError::WithUnread {
            unread: vec![cjin_store::Unread {
                kind: cjin_store::UnreadKind::EnvDigestRewritten { variable: "SECRET_A".into() },
                name: "receipt".into(),
                reason: "its value is replaced by its digest.".into(),
            }],
            error: Box::new(cjin_store::OpenError::Unreadable("broken".into())),
        });
        let mut findings = Vec::new();
        let error = super::prune_in(opened, &call, &mut findings, |_, _| {
            panic!("failed open must not continue pruning")
        }).unwrap_err();
        assert_eq!(error.message(), concat!(
            "4:store not ready, nothing removed: store unusable for this call: database error: broken\n",
            "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first",
        ));
        assert_eq!(findings, ["receipt: SECRET_A: its value is replaced by its digest."], "json={json}");
        let report = cjin_report::Report { findings, ..Default::default() };
        let rendered = super::super::problem_report::problem_report(
            report, &error, json, false, 0, &|_| None, &|| None, &|_| None, &|_| {},
        );
        if json {
            let report = rendered.unwrap();
            let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
            assert_eq!(value["findings"], serde_json::json!(["receipt: SECRET_A: its value is replaced by its digest."]));
            assert_eq!(value["fault"]["reason"], "store-not-ready");
        } else {
            let text = rendered.err().unwrap();
            assert_eq!(text.lines().next(), Some("finding: receipt: SECRET_A: its value is replaced by its digest."));
            assert_eq!(text.lines().last(), Some("cjin: tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
        }
    }
}

#[test]
fn prune_requires_the_live_folders_and_branches() {
    for live in [None, Some(Live { folders: vec!["repo".into()], commits: vec!["abc".into()] })] {
        let result = super::live(Prune { versions: vec![], live: live.clone() });
        match live {
            None => {
                let error = result.unwrap_err();
                assert!(error.contains("store not ready, nothing removed: git did not name the live folders and branches"), "{error}");
                assert_eq!(error.lines().next_back(), Some("tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
            }
            Some(set) => assert_eq!(result.unwrap().live, Some(set)),
        }
    }
}
