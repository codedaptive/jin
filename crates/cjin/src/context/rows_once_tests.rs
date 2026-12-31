// codechi:test zut
use super::unresolved_tests::{unresolved, unresolved_fault};
use super::RowsOnce;
use cjin_rows::RowSource;

#[test]
fn set_up_resolves_or_reports_the_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, resolves) in [("resolving top", true), ("missing top", false)] {
        let mut ctx = unresolved(temp.path());
        if resolves {
            ctx.evaluator = RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
                temp.path(), cjin_tree::CommitTree::from_paths(ctx.tracked.iter()), &ctx.tracked,
            ));
        }
        for attempt in 0..2 {
            match ctx.evaluator.set_up() {
                Ok(evaluator) => {
                    assert!(resolves, "{case}, attempt {attempt}");
                    assert_eq!(evaluator.top(), temp.path(), "{case}, attempt {attempt}");
                }
                Err(error) => {
                    assert!(!resolves, "{case}, attempt {attempt}: {error}");
                    assert_eq!(error, unresolved_fault(), "{case}, attempt {attempt}");
                }
            }
        }
    }
}
