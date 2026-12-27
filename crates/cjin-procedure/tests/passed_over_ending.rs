// codechi:test zit
mod stand_ins;

use cjin_procedure::{prove, Ask, World};
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use stand_ins::{id, Repo};

#[test]
fn unusable_store_after_a_run_names_one_pass_over() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("save_runs", "disk I/O error".into()));
    let (report, proved, _result) = repo.with_world(|world| {
        let world = World { ready: &|_| true, fits: &|_| true, ..*world };
        let ask = Ask {
            level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
            full: true, because: "asked".into(), jobs: 1, ..Ask::default()
        };
        let mut report = Report::default();
        let (proved, result) = prove(&world, &ask, &mut report);
        (report, proved, result)
    });
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "{text}");
    assert!(proved.launched > 0, "{text}");
    assert!(!report.ran.is_empty(), "{text}");
    assert_eq!(text.lines().filter(|line| line.contains("the time left did not fit the tests left")).count(), 1, "{text}");
    assert!(!text.contains("the bound passed"), "{text}");
}

macro_rules! passed_over_after_unkept_run_rows {
    ($($name:ident: $fresh_listing:literal, $outcome:literal, $exit:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/src.py", "2");
            let tests = [id("a/test_one.py"), id("a/test_three.py")];
            for test in &tests {
                if $outcome == "skipped" {
                    repo.outcomes.insert(test.clone(), "error".into());
                    repo.outputs.insert(test.clone(), "the test was skipped when run, so it proves nothing".into());
                } else {
                    repo.outcomes.insert(test.clone(), $outcome.into());
                    repo.untracked_reads.insert(test.clone(), vec!["a/untracked.py".into()]);
                }
            }
            if !$fresh_listing {
                repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")], &tests, &[], None).unwrap();
            }
            let started_at_pass_over = std::sync::atomic::AtomicUsize::new(0);
            let (report, proved, result) = repo.with_world(|world| {
                let ready = |_| {
                    let started = repo.started_cases.lock().unwrap().len();
                    if started > 0 {
                        let _ = started_at_pass_over.compare_exchange(0, started, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst);
                    }
                    started == 0
                };
                let world = World { ready: &ready, fits: &|_| true, ..*world };
                let ask = Ask {
                    level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
                    full: true, because: "asked".into(), jobs: 1, ..Ask::default()
                };
                let mut report = Report::default();
                let (proved, result) = prove(&world, &ask, &mut report);
                (report, proved, result)
            });
            let text = report.text();
            assert!(result.is_ok(), "{result:?}: {text}");
            assert_eq!(proved.launched, 1, "launched: {text}");
            let started_before_pass_over = started_at_pass_over.load(std::sync::atomic::Ordering::SeqCst);
            assert_eq!(started_before_pass_over, 1, "{text}");
            assert_eq!(repo.started_cases.lock().unwrap().len(), started_before_pass_over, "{text}");
            assert_eq!(proved.launched, started_before_pass_over, "{text}");
            if $outcome == "skipped" {
                assert!(report.ran.len() == 1 && report.ran[0].outcome == "skipped", "ran: {:?} {text}", report.ran.iter().map(|run| (&run.outcome, &run.result_id)).collect::<Vec<_>>());
                assert!(text.contains("skipped 1: py:a/test_one.py::test_one"), "skip line: {text}");
            } else {
                assert_eq!(report.ran.len(), 1, "{text}");
                assert_eq!(report.ran[0].outcome, $outcome, "{text}");
                assert!(report.ran[0].result_id.is_empty(), "{text}");
            }
            assert_eq!(proved.listings_saved, usize::from($fresh_listing), "{text}");
            assert_eq!(report.exit, $exit, "{text}");
            let pass_over = text.find("the time left did not fit the tests left").unwrap();
            assert!(!text.contains("the bound passed"), "{text}");
            if $fresh_listing {
                assert!(report.stop_line.as_deref().is_some_and(|line| line.starts_with("the time left did not fit the tests left")), "{text}");
                assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
            } else {
                assert!(!text.contains("refused:"), "{text}");
                assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
                let no_progress = text.find("and neither a finished test nor the whole listing of a root was saved").unwrap();
                assert!(pass_over < no_progress, "{text}");
            }
        })+
    };
}

passed_over_after_unkept_run_rows! {
    passed_over_with_unkept_run_and_cached_listing: false, "pass", 4,
    passed_over_with_unkept_run_and_saved_listing: true, "pass", 5,
    passed_over_after_only_a_skipped_run: false, "skipped", 4,
}

macro_rules! unfit_before_launch_rows {
    ($($name:ident: $fresh_listing:literal, $exit:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/src.py", "2");
            let tests = [id("a/test_one.py"), id("a/test_three.py")];
            if !$fresh_listing {
                repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")], &tests, &[], None).unwrap();
            }
            let (report, proved, result) = repo.with_world(|world| {
                let world = World { fits: &|_| false, ..*world };
                let ask = Ask {
                    level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
                    full: true, because: "asked".into(), jobs: 1, ..Ask::default()
                };
                let mut report = Report::default();
                let (proved, result) = prove(&world, &ask, &mut report);
                (report, proved, result)
            });
            let text = report.text();
            assert!(result.is_ok(), "{result:?}: {text}");
            assert_eq!(proved.launched, 0, "{text}");
            assert_eq!(proved.listings_saved, usize::from($fresh_listing), "{text}");
            assert_eq!(report.exit, $exit, "{text}");
            assert!(!text.contains("the bound passed"), "{text}");
            if $fresh_listing {
                let line = text.lines().last().unwrap_or("");
                assert!(line.starts_with("the time left did not fit the tests left"), "{text}");
                assert!(line.contains("tests left:") && line.contains("py:a/test_one.py::test_one")
                    && line.contains("py:a/test_three.py::test_three") && line.contains("(2)"), "{text}");
                assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
            } else {
                assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
                let pass_over = text.lines().position(|line| line.contains("the time left did not fit the tests left"));
                let no_progress = text.lines().position(|line| line.contains("and neither a finished test nor the whole listing of a root was saved"));
                assert!(matches!((pass_over, no_progress), (Some(first), Some(second)) if first < second), "{text}");
            }
        })+
    };
}

unfit_before_launch_rows! {
    unfit_before_launch_with_saved_listing: true, 5,
    unfit_before_launch_with_cached_listing: false, 4,
}
