// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use crate::prove::{bound::Bound, ProveArgs};
use cjin_procedure::{DefaultBase, Proved};
use cjin_report::Report;

#[test]
fn prove_in_stops_before_launch_for_an_unresolved_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, level) in [("unresolved worktree", "zut")] {
        let args = ProveArgs { level: level.into(), ..Default::default() };
        let bound = Bound::new(None, std::time::Instant::now());
        let mut report = Report::default();
        let mut proved = Proved::default();
        let result = super::prove_in(
            unresolved(temp.path()), &args, &bound,
            ("main".into(), "0123456789abcdef0123456789abcdef01234567".into(), DefaultBase::None), &mut report, &mut proved,
        );
        assert_eq!(result, Err(cjin_runner::RunFault::Failed(unresolved_fault())), "{case}");
        assert_eq!(proved.launched, 0, "{case}");
        assert!(report.ran.is_empty(), "{case}");
    }
}
