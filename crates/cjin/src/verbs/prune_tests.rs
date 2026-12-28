// codechi:test zut
use cjin_store::{Live, Prune};
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use crate::store_call::StoreCall;

#[test]
fn prune_in_stops_for_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, json) in [("text", false), ("json", true)] {
        assert_eq!(
            super::prune_in(unresolved(temp.path()), json, &StoreCall::saying(|_| panic!()), &mut Vec::new()),
            Err(unresolved_fault().into()), "{case}",
        );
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
