// codechi:test zut
use super::{live_ids, Live, State};
use cjin_store::Holder;

#[test]
fn an_empty_live_commit_never_names_a_holder() {
    let mut state = State::default();
    for (commit, id) in [("", "unknown"), ("head", "known")] {
        let holder = Holder {
            folder: id.into(), commit: Some(commit.into()), results: vec![id.into()], receipts: vec![], listings: vec![],
        };
        state.commits.insert(commit.into(), ((1, 2, 3), holder.into()));
    }
    let live = Live { folders: vec![], commits: vec![String::new(), "head".into()] };
    assert_eq!(live_ids(&state, &live).0, ["known".to_owned()].into());
}
