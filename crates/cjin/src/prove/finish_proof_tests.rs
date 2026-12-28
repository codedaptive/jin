// codechi:test zut
use crate::context::unresolved_tests::unresolved;
use crate::prove::{bound::Bound, ProveArgs};
use crate::store_call::StoreCall;
use cjin_cases::{ToolFault, NO_PROGRESS, STORE_NOT_READY};
use cjin_procedure::Proved;
use cjin_report::{LateFault, Report, StopKind};
use cjin_store::{Faults, History};
use std::time::{Duration, Instant};
use store_memory::Memory;

const CORE: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";

#[test]
fn finish_proof() {
    let temp = tempfile::tempdir().unwrap();
    let args = ProveArgs { plan: true, ..Default::default() };
    let told = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    for (case, build_stop, exit, findings, stop_line) in [
        ("a build failure stop", true, 1, vec![told], None),
        ("no stop", false, 5, vec![], Some(told)),
    ] {
        let bound = Bound::new(None, Instant::now()).with_stop(|| true);
        let mut report = Report::default();
        let proved = Proved { launched: 1, stopped: 1, ..Default::default() };
        let saved = super::finish_proof(
            &args, &bound, None, &mut report, &unresolved(temp.path()), &Memory::default(), &StoreCall::new(),
            (proved, None, None, build_stop),
        );
        assert!(!saved, "{case}");
        assert_eq!(report.exit, exit, "{case}");
        assert_eq!(report.findings, findings, "{case}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{case}");
    }
}

#[test]
fn finish_proof_with_a_store_cause_keeps_ran_feedback() {
    for row in ["store cause"] {
        let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
        let ctx = unresolved(std::path::Path::new("/no-such-state/jin"));
        let bound = Bound::new(None, Instant::now()).with_stop(|| false);
        let db = Memory::default();
        let call = StoreCall::new();
        let cause = Some("store not ready, results not kept: disk unavailable".to_owned());
        let mut report = Report { ran: vec![cjin_report::Ran {
            case: cjin_cases::TestCase {
                id: "py:t".into(), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: "t".into() },
            },
            outcome: "pass".into(), reason: None, why_error: String::new(), seconds: 6.0, result_id: String::new(),
            output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 6000,
        }], ..Report::default() };
        super::finish_proof(&args, &bound, None, &mut report, &ctx, &db, &call, (Proved::default(), cause, None, false));
        assert!(report.feedback.iter().any(|feedback| feedback.kind == "slow"), "{row}");
        assert!(db.findings().unwrap().is_empty(), "{row}");
    }
}

#[test]
fn a_full_run_ended_before_its_size_line_names_its_reason() {
    let mut failed = Vec::new();
    for (row, size, expected) in [
        ("no size line", None, 1),
        ("size line said", Some("size: this proof runs no test. full run: r."), 0),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let args = ProveArgs::parse(&["--level", "zut", "--full", "--because", "r"].map(String::from)).unwrap();
            let bound = Bound::new(None, Instant::now()).with_stop(|| false);
            let mut report = Report { size: size.map(str::to_owned), ..Report::default() };
            super::finish_proof(
                &args, &bound, None, &mut report, &unresolved(std::path::Path::new("/no-such-state/jin")),
                &Memory::default(), &StoreCall::new(),
                (Proved::default(), Some("store not ready, nothing run: busy".to_owned()), None, false),
            );
            assert_eq!(report.findings.iter().filter(|line| *line == "full run: r").count(), expected, "{row}");
        });
        if checked.is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_build_stop_names_a_repeated_fault_once() {
    let temp = tempfile::tempdir().unwrap();
    let args = ProveArgs { plan: false, ..Default::default() };
    let bound = Bound::new(None, Instant::now()).with_stop(|| false);
    let db = Memory::default();
    let faults = Faults::from([("t".into(), "m".into())]);
    db.update_faults(&[], &faults).unwrap();
    let mut report = Report::default();
    let saved = super::finish_proof(
        &args, &bound, None, &mut report, &unresolved(temp.path()), &db, &StoreCall::new(),
        (Proved { faults, ..Default::default() }, None, None, true),
    );
    let repeated = "t gave the same fault on two consecutive attempts. m";
    assert!(saved);
    assert_eq!(report.exit, 1);
    assert_eq!(report.findings, [repeated]);
    assert_eq!(db.findings().unwrap(), [("repeated fault".to_string(), repeated.to_string())]);
}

#[test]
fn a_store_not_ready_fault_with_no_kept_stop_is_not_saved_again() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let ctx = unresolved(std::path::Path::new("/no-such-state/jin"));
    let not_ready = || vec![ToolFault::new(STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first")];
    for (row, faults, stop_kept, cause, saved) in [
        ("store not ready, no stop", not_ready(), None, None, false),
        ("store not ready, stop kept", not_ready(), Some(true), None, true),
        ("no fault, stop not kept", vec![], Some(false), None, false),
        ("no fault, no stop", vec![], None, None, true),
        ("a cause", vec![], None, Some("store not ready, nothing run: r"), false),
    ] {
        let bound = Bound::new(None, Instant::now()).with_stop(|| false);
        let db = Memory::default();
        let mut report = Report { faults, stop_kept, ..Report::default() };
        let proof = (Proved::default(), cause.map(str::to_owned), None, false);
        let result = super::finish_proof(&args, &bound, None, &mut report, &ctx, &db, &StoreCall::new(), proof);
        assert_eq!(result, saved, "{row}");
    }
}

#[test]
fn the_ending_says_whether_what_finished_is_kept_once_something_launched() {
    const STOPPED: fn() -> bool = || true;
    const RUNNING: fn() -> bool = || false;
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let ctx = unresolved(std::path::Path::new("/no-such-state/jin"));
    let saved_line = "Jin was told to stop; 1 run ended. Run the same command again to do the work. What finished is saved.";
    let unkept_line = "Jin was told to stop; 1 run ended. Run the same command again to do the work. What finished is not kept.";
    let busy = "store not ready, results not kept: busy";
    for (row, stop_line, stop_kept, cause, signal, launched, saved, line_after, kept_after, findings) in [
        ("core's told ending, saved", Some(CORE), None, None, RUNNING, 1, true, Some(saved_line), Some(true), vec![]),
        ("core marked it not kept", Some(CORE), Some(false), None, RUNNING, 1, false, Some(unkept_line), Some(false), vec![]),
        ("a store cause", Some(CORE), None, Some(busy), RUNNING, 1, false, Some(unkept_line), Some(false), vec![busy]),
        ("nothing launched", Some(CORE), None, None, RUNNING, 0, true, Some(CORE), None, vec![]),
        ("cli's told line, saved", None, None, None, STOPPED, 1, true,
            Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved."), Some(true), vec![]),
    ] {
        let bound = Bound::new(None, Instant::now()).with_stop(signal);
        let db = Memory::default();
        let mut report = Report {
            stop_line: stop_line.map(str::to_owned), stop_kind: stop_line.into_iter().map(|_| StopKind::Told).collect(),
            stop_kept, ..Report::default()
        };
        let proof = (Proved { launched, stopped: launched, ..Proved::default() }, cause.map(str::to_owned), None, false);
        let result = super::finish_proof(&args, &bound, None, &mut report, &ctx, &db, &StoreCall::new(), proof);
        assert_eq!(result, saved, "{row}");
        assert_eq!(report.stop_line.as_deref(), line_after, "{row}");
        assert_eq!(report.stop_kept, kept_after, "{row}");
        assert_eq!(report.findings, findings, "{row}");
    }
}

#[test]
fn a_told_stop_with_work_left_and_a_lost_save_exits_without_repeat() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let ctx = unresolved(std::path::Path::new("/no-such-state/jin"));
    let bound = Bound::new(None, Instant::now()).with_stop(|| true);
    let mut report = Report { remaining: 2, ..Report::default() };
    let proof = (Proved { launched: 1, stopped: 1, ..Proved::default() }, Some("store not ready, results not kept: busy".into()), None, false);
    let saved = super::finish_proof(&args, &bound, None, &mut report, &ctx, &Memory::default(), &StoreCall::new(), proof);
    assert!(!saved);
    assert_eq!(report.exit, 4);
    assert!(report.findings.iter().all(|line| !line.contains("left to run")), "{:?}", report.findings);
    assert!(report.findings.iter().chain(report.stop_line.iter()).all(|text| text.lines().all(|line| !line.ends_with("Repeat the same command."))));
}

#[test]
fn a_store_met_late_after_the_bound_exits_4_with_the_fault_named() {
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    let ctx = unresolved(std::path::Path::new("/no-such-state/jin"));
    let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2)).with_stop(|| false);
    let findings = [
        "The store was first found not ready after the stop.",
        "0 test runs started, and neither a finished test nor the whole listing of a root was saved.",
        "store not ready, nothing run: busy",
    ];
    let mut report = Report { exit: 4, findings: findings.map(str::to_owned).to_vec(), ..Report::default() };
    report.add_fault(ToolFault::new(NO_PROGRESS, "a longer --within, or none"));
    report.add_late_fault(LateFault {
        fault: ToolFault::new(STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first"),
        met: Instant::now(),
    });
    let proof = (Proved::default(), None, None, false);
    let saved = super::finish_proof(&args, &bound, None, &mut report, &ctx, &Memory::default(), &StoreCall::new(), proof);
    assert!(!saved);
    assert_eq!(report.exit, 4);
    assert_eq!(report.findings, findings);
    let text = report.text();
    let faults: Vec<_> = text.lines().filter(|line| line.starts_with("tool fault: ")).collect();
    assert_eq!(faults, [
        "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first",
        "tool fault: no-progress; slower path: a longer --within, or none",
    ], "{text}");
    assert_eq!(text.lines().last(), faults.last().copied(), "{text}");
}
