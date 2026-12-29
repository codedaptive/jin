// codechi:test zut
use crate::with_prune_context::with_prune_context;
use std::collections::BTreeSet;

#[test]
fn prune_borrows_the_context_and_any_supplied_runners() {
    let temp = tempfile::tempdir().unwrap();
    let top = temp.path();
    let tracked = BTreeSet::new();
    let ctx = crate::context::Context {
        repo: cjin_repo::Repo { top: top.into(), id: Some("test".into()) },
        config: Default::default(),
        failed: Default::default(),
        evaluator: crate::context::RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
            top, cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked,
        )),
        tracked,
        left_out: BTreeSet::new(),
        state_folder: top.join("state"),
        name: Some("test".into()),
        state: Some(top.join("state/test")),
        tools: None,
    };
    let events = |_| cjin_rows::WatchedChanges::default();
    let ting = cjin_ting_cli::CliTing::from_env(top);
    let runners: &dyn cjin_procedure::Runners = &crate::runners::Runners::for_listing(&ctx, &events, &ting);
    for supplied in [None, Some(runners)] {
        with_prune_context(&ctx, supplied, |prune| {
            assert!(std::ptr::eq(prune.top, ctx.repo.top.as_path()));
            assert!(std::ptr::eq(prune.config, &ctx.config));
            assert_eq!(std::ptr::addr_eq(prune.runners, runners), supplied.is_some());
        });
    }
}
