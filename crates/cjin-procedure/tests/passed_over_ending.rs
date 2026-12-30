// codechi:test zit
mod stand_ins;

use cjin_procedure::{prove, Ask};
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use stand_ins::{id, Repo};

#[test]
fn unusable_store_after_a_run_names_store_not_ready_and_no_pass_over() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.outcomes.retain(|test, _| test == "py:a/test_one.py::test_one" || test == "py:b/test_b.py::test_b");
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.unusable_at = Some(("save_runs", "disk I/O error".into()));
    let (report, proved, result) = repo.with_world(|world| {
        let ask = Ask {
            level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(),
            full: false, because: "asked".into(), jobs: 1, ..Ask::default()
        };
        let mut report = Report::default();
        let (proved, result) = prove(world, &repo.store, None, &ask, &mut report);
        (report, proved, result)
    });
    let text = report.text();
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "{text}");
    assert_eq!(proved.launched, 1, "{text}");
    assert_eq!(*repo.started_cases.lock().unwrap(), [id("a/test_one.py")], "{text}");
    assert!(report.ran.iter().any(|run| run.case.id == id("a/test_one.py")), "{text}");
    assert!(report.pending.iter().any(|(case, _)| case.id == id("b/test_b.py")), "{text}");
    assert!(!report.passed_over, "{text}");
    assert!(report.bound_left.tests.is_empty(), "{text}");
    assert!(!text.lines().any(|line| line.contains("the time left did not fit the tests left")), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == cjin_cases::STORE_NOT_READY), "{text}");
    assert_eq!(report.exit, 4, "{text}");
    assert!(matches!(&result, Err(cjin_runner::RunFault::Failed(error)) if error.contains(cjin_cases::STORE_NOT_READY_NOT_KEPT)), "{result:?}: {text}");
    assert!(!text.contains("the bound passed"), "{text}");
}

macro_rules! passed_over_after_unkept_run_rows {
    ($($name:ident: $fresh_listing:literal, $outcome:literal, $exit:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/src.py", "2");
            let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py", "a/test_three.py"]);
            for test in &tests {
                if $outcome == "skipped" {
                    repo.outcomes.insert(test.clone(), "error".into());
                    repo.outputs.insert(test.clone(), "the runner did not run exactly one test: 1 skipped".into());
                } else {
                    repo.outcomes.insert(test.clone(), $outcome.into());
                    repo.untracked_reads.insert(test.clone(), vec!["a/untracked.py".into()]);
                }
            }
            if !$fresh_listing {
                repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")], &tests, &[], None, &test_files).unwrap();
            }
            let started_at_pass_over = std::sync::atomic::AtomicUsize::new(0);
            let fits = |_| {
                let started = repo.started_cases.lock().unwrap().len();
                if started > 0 {
                    let _ = started_at_pass_over.compare_exchange(0, started, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst);
                }
                started == 0
            };
            let (report, proved, result) = repo.with_fits(fits, |world| {
                let ask = Ask {
                    level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
                    full: true, because: "asked".into(), jobs: 1, ..Ask::default()
                };
                let mut report = Report::default();
                let (proved, result) = prove(world, &repo.store, None, &ask, &mut report);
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

macro_rules! first_launch_made_when_nothing_fits_rows {
    ($($name:ident: $fresh_listing:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/src.py", "2");
            let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py", "a/test_three.py"]);
            if !$fresh_listing {
                repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")], &tests, &[], None, &test_files).unwrap();
            }
            for test in &tests {
                repo.store.save_run(&SavedRun {
                    test, key: "earlier", rows: &[Row::new(WT, "a/src.py", "1")], duration_ms: Some(5),
                    platform: "test", outcome: "pass", output: "", caller: "", group: None, reason: None,
                }, &[]).unwrap();
            }
            repo.time_left = Some(std::time::Duration::ZERO);
            let (report, proved, result) = repo.with_world(|world| {
                let ask = Ask {
                    level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
                    full: true, because: "asked".into(), jobs: 1, ..Ask::default()
                };
                let mut report = Report::default();
                let (proved, result) = prove(world, &repo.store, None, &ask, &mut report);
                (report, proved, result)
            });
            let text = report.text();
            assert!(result.is_ok(), "{result:?}: {text}");
            assert_eq!(proved.launched, 1, "{text}");
            assert_eq!(report.ran.len(), 1, "{text}");
            assert_eq!(report.ran[0].case.id, "py:a/test_one.py::test_one", "{text}");
            assert_eq!(report.bound_left.tests, ["py:a/test_three.py::test_three"], "{text}");
            assert_eq!(proved.listings_saved, usize::from($fresh_listing), "{text}");
            assert_eq!(report.exit, 5, "{text}");
            let line = report.stop_line.as_deref().unwrap_or("");
            assert!(line.starts_with("the time left did not fit the tests left"), "{text}");
            assert!(line.contains("tests left: py:a/test_three.py::test_three (1)"), "{text}");
            assert!(!line.contains("py:a/test_one.py::test_one"), "{text}");
            assert!(!text.contains("the bound passed"), "{text}");
            assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
        })+
    };
}

first_launch_made_when_nothing_fits_rows! {
    first_launch_made_when_nothing_fits_with_saved_listing: true,
    first_launch_made_when_nothing_fits_with_cached_listing: false,
}

#[test]
fn passed_over_batch_remains_named_after_a_later_batch_runs() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into(), "c".into()];
    repo.default_zones = vec!["a".into(), "b".into(), "c".into()];
    repo.outcomes.retain(|test, _| test == "py:a/test_one.py::test_one" || test == "py:b/test_b.py::test_b");
    repo.outcomes.insert(id("c/test_c.py"), "pass".into());
    repo.declared.push(("c/test_c.py".into(), "zut".into()));
    repo.base.insert("c/src.py".into(), "1".into());
    repo.base.insert("c/test_c.py".into(), "ac00000000000000000000000000000000000000".into());
    repo.states.insert("c/test_c.py".into(), "ac00000000000000000000000000000000000000".into());
    repo.blobs.insert("ac00000000000000000000000000000000000000".into(), "# codechi:test zut\npass\n".into());
    repo.reaches.insert("c/src.py".into(), vec!["c/test_c.py".into()]);
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.edit("c/src.py", "2");
    let passed_over = AtomicBool::new(false);
    let fits = |_| repo.started_cases.lock().unwrap().is_empty() || passed_over.swap(true, Ordering::SeqCst);
    let (report, proved, result) = repo.with_fits(fits, |world| {
        let ask = Ask {
            level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(),
            full: false, because: "asked".into(), jobs: 1, ..Ask::default()
        };
        let mut report = Report::default();
        let (proved, result) = prove(world, &repo.store, None, &ask, &mut report);
        (report, proved, result)
    });
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(proved.launched, 2, "{text}");
    assert_eq!(*repo.started_cases.lock().unwrap(), [id("a/test_one.py"), id("c/test_c.py")], "{text}");
    assert_eq!(report.ran.iter().map(|run| run.case.id.as_str()).collect::<Vec<_>>(),
        ["py:a/test_one.py::test_one", "py:c/test_c.py::test_c"], "{text}");
    assert_eq!(report.bound_left.tests, ["py:b/test_b.py::test_b"], "{text}");
    let line = report.stop_line.as_deref().unwrap_or("");
    assert!(line.starts_with("the time left did not fit the tests left"), "{text}");
    assert!(line.contains("tests left: py:b/test_b.py::test_b (1)"), "{text}");
    assert!(!line.contains("py:a/test_one.py::test_one") && !line.contains("py:c/test_c.py::test_c"), "{text}");
    assert!(!text.contains("the bound passed"), "{text}");
    assert_eq!(report.exit, 5, "{text}");
}
