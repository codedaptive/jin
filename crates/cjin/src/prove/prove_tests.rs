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

#[test]
fn events_since_reports_nothing_without_a_watcher() {
    let events = super::events_since(None, std::time::SystemTime::now());
    assert!(events.written.is_empty());
    assert!(events.named.is_empty());
    assert!(!events.late);
    assert_eq!(events.mark_error, None);
}

#[test]
fn resolve_base_records_the_fault_after_lookup() {
    let met = std::time::Instant::now();
    for (base, cause) in [(
        "main",
        "git rev-parse --verify --quiet --end-of-options main^{commit}: fatal: bad object",
    )] {
        let looked_up = std::cell::Cell::new(false);
        let result = super::resolve_base(base, true, || {
            looked_up.set(true);
            cjin_repo::CommitAnswer::Fault(cjin_runner::RunFault::Failed(cause.into()))
        }, || {
            assert!(looked_up.get(), "clock called before lookup");
            met
        });
        assert_eq!(result, Err(cjin_runner::StepFault::Tool(cjin_runner::MetFault {
            fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
            cause: cause.into(),
            met,
        })));
    }
}
