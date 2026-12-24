// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use cjin_report::Report;

#[test]
fn proven_in_stops_for_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, level) in [("declared level", "zut")] {
        let mut ctx = unresolved(temp.path());
        ctx.config.levels = vec![level.into()];
        let mut report = Report::default();
        assert_eq!(super::proven_in(ctx, level.into(), None, false, &mut report), Err(unresolved_fault()), "{case}");
        assert!(report.ran.is_empty(), "{case}");
    }
}
