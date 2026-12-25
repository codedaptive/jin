// codechi:test zut
use super::Context;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn unresolved(state: &Path) -> Context {
    let top = Path::new("/no-such-top/jin");
    let tracked = BTreeSet::new();
    Context {
        repo: cjin_repo::Repo { top: top.into(), id: "test".into() },
        config: Default::default(),
        evaluator: super::RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
            top, cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked,
        )),
        tracked,
        left_out: BTreeSet::new(),
        state_folder: state.into(),
        name: "test".into(),
        state: state.join("test"),
        tools: None,
    }
}

pub(crate) fn unresolved_fault() -> String {
    let error = Path::new("/no-such-top/jin").canonicalize().unwrap_err();
    format!("4:/no-such-top/jin: {error}\ntool fault: worktree-unresolved; slower path: The same command from the worktree opened by its real path")
}
