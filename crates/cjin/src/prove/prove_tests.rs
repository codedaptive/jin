// codechi:test zit
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use crate::prove::{bound::Bound, ProveArgs};
use cjin_procedure::{DefaultBase, Proved};
use cjin_report::Report;

#[test]
fn prove_in_reports_a_head_read_fault_before_writing_a_call() {
    for head in ["corrupt"] {
        let top = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let (ctx, _) = crate::context::unresolved_tests::git_context(top.path(), state.path(), head);
        let sql = crate::context::unresolved_tests::watch_calls(&ctx);
        let args = ProveArgs { level: "zut".into(), ..Default::default() };
        let bound = Bound::new(None, std::time::Instant::now());
        let mut report = Report::default();
        let mut proved = Proved::default();
        let error = super::prove_in(ctx, &args, &bound, ("main".into(), None, DefaultBase::None), &mut report, &mut proved)
            .unwrap_err();
        let count: i64 = sql.query_row("SELECT count(*) FROM test_started_calls", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0, "{head}");
        let fault = cjin_cases::ToolFault::from_text(&error);
        assert!(fault.is_some(), "{head}: {error}");
        assert_eq!(fault.unwrap().reason, "git", "{head}");
        assert!(cjin_cases::ToolFault::cause(&error).is_some_and(|cause| cause.starts_with("git rev-parse")), "{head}: {error}");
    }
}

#[test]
fn prove_in_stops_before_launch_for_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, level) in [("unresolved worktree", "zut")] {
        let args = ProveArgs { level: level.into(), ..Default::default() };
        let bound = Bound::new(None, std::time::Instant::now());
        let mut report = Report::default();
        let mut proved = Proved::default();
        let result = super::prove_in(
            unresolved(temp.path()), &args, &bound, ("main".into(), None, DefaultBase::None), &mut report, &mut proved,
        );
        assert_eq!(result, Err(unresolved_fault()), "{case}");
        assert_eq!(proved.launched, 0, "{case}");
        assert!(report.ran.is_empty(), "{case}");
    }
}
