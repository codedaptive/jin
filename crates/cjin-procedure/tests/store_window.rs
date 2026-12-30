// codechi:test zit
mod stand_ins;

use stand_ins::{id, ran, Repo};
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

macro_rules! read_window_rows {
    ($($name:ident: ($opens:expr, $at:expr, $window:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.reads_window.recovers = Some($opens);
            let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new($at));
            assert_eq!(*repo.reads_window.totals.lock().unwrap(), [Duration::from_secs($window)]);
            assert_eq!(repo.ready_calls.load(Relaxed), 1);
            if $opens {
                assert!(result.is_ok(), "{result:?}; {}", report.text());
                assert_eq!(ran(&report), [id("a/test_one.py")]);
                assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
            } else {
                assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: read budget passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
                assert!(report.ran.is_empty(), "{}", report.text());
                assert_eq!(repo.reads_window.prunes.load(Relaxed), 1);
                assert!(!report.findings.iter().any(|line| line.starts_with("prune not done: ")), "{}", report.text());
            }
        })+
    };
}

read_window_rows! {
    slow_reads_recover_without_widening: (true, 0, 300),
    spent_window_stops_then_prunes: (false, 0, 300),
    window_ends_300_s_after_the_call_starts: (false, 10, 290),
}

macro_rules! stopped_slow_store_rows {
    ($($name:ident: $at:literal, $left:literal, $bound:literal, $named:literal, $tie:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if !stand_ins::told_row_in_child(stringify!($name), stringify!($name)) { return; }
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/src.py", "2");
            repo.reads_window.recovers = Some(false);
            repo.reads_window.usable_while_passed = true;
            if $bound {
                repo.reads_window.bound_at_ting_after_failure = true;
            } else {
                repo.reads_window.stop_at_ting_after_failure = Some(Duration::from_secs($left));
            }
            repo.unusable_at = Some(("receipt_for", "read budget passed".into()));
            let (report, proved, result) = repo.with_world(|world| {
                let ask = cjin_procedure::Ask {
                    level: "rit".into(), base: "HEAD".into(), commit: "HEAD".into(), full: true,
                    because: "asked".into(), jobs: 1, ..Default::default()
                };
                let mut report = cjin_report::Report::default();
                let clock = || Duration::from_secs(if cjin_runner::stop_requested() || cjin_runner::deadline().is_some() { $at } else { 0 });
                let (proved, result) = cjin_procedure::prove_on_clock(world, &repo.store, None, &ask, &mut report, &clock);
                (report, proved, result)
            });
            let text = report.text();
            assert!(repo.reads_window.failure_seen.load(Relaxed), "{result:?}: {text}");
            if $bound {
                assert!(cjin_runner::deadline().is_some_and(|end| end <= std::time::Instant::now()), "{result:?}: {text}");
                assert!(!cjin_runner::stop_requested(), "{result:?}: {text}");
            } else {
                assert!(cjin_runner::stop_requested(), "{result:?}: {text}");
            }
            assert!(!text.contains("first found not ready after the stop"), "{result:?}: {text}");
            assert!(repo.reads_window.totals.lock().unwrap().is_empty(), "{result:?}: {text}");
            assert_eq!(proved.launched, 0, "{result:?}: {text}");
            assert!(report.ran.is_empty(), "{result:?}: {text}");
            if $named {
                assert_eq!(report.exit, 4, "{result:?}: {text}");
                assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: read budget passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{text}");
            } else if $tie {
                assert_eq!(report.exit, 4, "{result:?}: {text}");
                assert!(text.contains("store not ready, nothing run: read budget passed"), "{result:?}: {text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{result:?}: {text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{result:?}: {text}");
                assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{result:?}: {text}");
                assert!(!format!("{result:?}").contains("store not ready"), "{result:?}: {text}");
            } else {
                assert_eq!(report.exit, 5, "{result:?}: {text}");
                assert!(!text.contains("store not ready"), "{result:?}: {text}");
                assert!(!format!("{result:?}").contains("store not ready"), "{result:?}: {text}");
                assert!(!report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{result:?}: {text}");
            }
        })+
    };
}

stopped_slow_store_rows! {
    told_after_slow_store_window: 400, 200, false, true, false,
    told_before_slow_store_window: 200, 400, false, false, false,
    bound_after_slow_store_window: 400, 0, true, true, false,
    bound_tie_slow_store_window: 200, 0, true, false, true,
}

fn prune_feedback_case(launch: bool, latch_after_launch: bool) {
    let run = |fails: bool| {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.reads_window.recovers = Some(false);
        repo.reads_window.usable_while_passed = launch;
        if fails {
            repo.reads_window.prune_fails = Some(if latch_after_launch {
                "because Jin was told to stop".into()
            } else {
                "disk full".into()
            });
        }
        if latch_after_launch {
            repo.unusable_at = Some(("save_runs", "save failed".into()));
        }
        let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new(0));
        assert_eq!(repo.reads_window.prune_attempts.load(Relaxed), 1, "{}", report.text());
        if launch {
            assert!(!report.ran.is_empty(), "{}", report.text());
        } else {
            assert_eq!(result, Err(cjin_runner::RunFault::Failed("4:store not ready, nothing run: read budget passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())));
            assert_eq!(report.exit, 4, "{}", report.text());
            assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{}", report.text());
        }
        if latch_after_launch {
            assert!(repo.reads_window.failure_seen.load(Relaxed), "{}", report.text());
            assert!(matches!(&result, Err(cjin_runner::RunFault::Failed(error)) if error.contains("store not ready, results not kept: save failed")), "{result:?}; {}", report.text());
        }
        (report, result)
    };
    let (control, control_result) = run(false);
    let (report, result) = run(true);
    assert_eq!(report.exit, control.exit, "{}", report.text());
    assert_eq!(result, control_result, "{}", report.text());
    assert_eq!(report.faults.iter().map(|fault| &fault.reason).collect::<Vec<_>>(), control.faults.iter().map(|fault| &fault.reason).collect::<Vec<_>>(), "{}", report.text());
    let expected = if latch_after_launch {
        "prune not done: because Jin was told to stop; what it did not remove waits for the next prune"
    } else {
        "prune not done: disk full; what it did not remove waits for the next prune"
    };
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("prune not done: ")).map(String::as_str).collect::<Vec<_>>(), [expected], "{}", report.text());
    assert_eq!(report.text().lines().filter(|line| *line == format!("finding: {expected}")).count(), 1, "{}", report.text());
}

macro_rules! prune_feedback_rows {
    ($($name:ident: ($launch:literal, $latch:literal)),+ $(,)?) => {
        $(#[test] fn $name() { prune_feedback_case($launch, $latch); })+
    };
}

prune_feedback_rows! {
    prune_feedback_spent_window: (false, false),
    prune_feedback_after_launch: (true, false),
    prune_feedback_survives_stop_rewrite: (true, true),
}

#[test]
fn prune_feedback_read_only_refusal_is_one_line() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.reads_window.recovers = Some(false);
    repo.reads_window.usable_while_passed = true;
    repo.reads_window.prune_fails = Some(cjin_store::ReadOnlyRefusal::new("prune_after_stop").to_string());
    let (report, _) = repo.prove_picked_on_clock(&AtomicU64::new(0));
    assert_eq!(repo.reads_window.prune_attempts.load(Relaxed), 1, "{}", report.text());
    let expected = "prune not done: a write reached a store Jin opened read-only and the store refused it (prune_after_stop).; what it did not remove waits for the next prune";
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("prune not done: ")).map(String::as_str).collect::<Vec<_>>(), [expected], "{}", report.text());
    assert_eq!(report.text().lines().filter(|line| *line == format!("finding: {expected}")).count(), 1, "{}", report.text());
}

#[test]
fn prune_feedback_plan_does_not_prune() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.reads_window.recovers = Some(false);
    repo.reads_window.prune_fails = Some("disk full".into());
    let (report, result) = repo.prove("zut", Some("a"), true, false);
    assert_eq!(result, Err(cjin_runner::RunFault::Failed("4:store not ready, nothing run: read budget passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())));
    assert_eq!(repo.reads_window.totals.lock().unwrap().len(), 1, "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.starts_with("prune not done: ")), "{}", report.text());
    assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
    assert_eq!(repo.reads_window.prune_attempts.load(Relaxed), 0);
}

#[test]
fn spent_window_at_stop_names_store_not_ready_once() {
    if std::env::var_os("CJIN_SPENT_WINDOW_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "spent_window_at_stop_names_store_not_ready_once", "--nocapture"])
            .env("CJIN_SPENT_WINDOW_CHILD", "1")
            .output().unwrap();
        assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        return;
    }
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.reads_window.recovers = Some(false);
    repo.reads_window.stop_on_window = true;
    let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new(0));
    let text = report.text();
    assert_eq!(repo.reads_window.totals.lock().unwrap().len(), 1, "{result:?}: {text}");
    assert!(cjin_runner::stop_requested(), "{result:?}: {text}");
    assert_eq!(report.faults.iter().filter(|fault| fault.reason == "store-not-ready").count(), 1, "{text}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "store not ready, nothing run: read budget passed").count(), 1, "{result:?}: {text}");
}

#[test]
fn prune_feedback_unspent_budget_does_not_prune() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.reads_window.prune_fails = Some("disk full".into());
    let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new(0));
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.starts_with("prune not done: ")), "{}", report.text());
    assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
    assert_eq!(repo.reads_window.prune_attempts.load(Relaxed), 0);
}
