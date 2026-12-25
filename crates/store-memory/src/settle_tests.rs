// codechi:test zut
use super::{Holder, State};

#[test]
fn an_explicit_holder_without_a_commit_settles_only_its_folder() {
    for commit in [None, Some(String::new())] {
        let mut state = State::default();
        let holder = Holder { folder: "/work".into(), commit, results: vec![], receipts: vec![], listings: vec![] };
        state.settle((1, 2, 3), &holder);
        assert_eq!(state.folders[&holder.folder].1.commit, None, "{holder:?}");
        assert!(state.commits.is_empty(), "{holder:?}");
    }
}

#[test]
fn settle_compares_each_owner_separately_on_tied_starts() {
    let mut state = State::default();
    let later = Holder {
        folder: "/work".into(), commit: Some("same".into()), results: vec!["later".into()],
        receipts: vec![], listings: vec![],
    };
    state.settle((100, 4, 3), &later);
    let by_id = Holder { folder: "/other".into(), results: vec!["by-id".into()], ..later.clone() };
    state.settle((100, 4, 2), &by_id);
    let by_pid = Holder { commit: Some("other".into()), results: vec!["by-pid".into()], ..later.clone() };
    state.settle((100, 3, 4), &by_pid);
    assert_eq!(state.folders[&later.folder].1.results, ["later"]);
    assert_eq!(state.commits["same"].1.results, ["later"]);
    assert_eq!(state.folders[&by_id.folder].1.results, ["by-id"]);
    assert_eq!(state.commits["other"].1.results, ["by-pid"]);
}
