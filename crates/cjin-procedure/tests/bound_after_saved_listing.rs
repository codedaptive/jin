// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use stand_ins::Repo;
use std::collections::BTreeSet;
use std::time::Instant;

fn ran_in_child(name: &str) -> bool {
    if std::env::var_os("CJIN_SAVED_LISTING_BOUND_CHILD").is_some() {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CJIN_SAVED_LISTING_BOUND_CHILD", "1")
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success() && stdout.contains("test result: ok. 1 passed"), "{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
    true
}

#[test]
fn bound_after_a_saved_listing_reports_work_left() {
    if ran_in_child("bound_after_a_saved_listing_reports_work_left") {
        return;
    }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.bound_at_placement = true;
    repo.placement_error = Some(stand_ins::ting_cut());
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert!(cjin_runner::deadline().is_some_and(|end| end <= Instant::now()));
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"]);
    assert_eq!(proved.listings_saved, 1);
    assert_eq!(proved.launched, 0);
    assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);
    assert_eq!(report.exit, 5, "{}", report.text());
    assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Bound]));
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    assert!(!report.text().contains("roots not listed"), "{}", report.text());
    let left = "the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_one (1); 0 test runs started.";
    assert_eq!(report.stop_line.as_deref(), Some(left), "{}", report.text());
    let wait = format!("finding: the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
    let text = report.text();
    assert_eq!(text.lines().filter(|line| *line == wait).count(), 1, "{text}");
    assert_eq!(text.lines().last(), Some(left), "{text}");
    assert!(stand_ins::in_order(&text, &[&wait, left]), "{text}");
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn told_after_bound_with_saved_listing_keeps_bound_line_last() {
    if ran_in_child("told_after_bound_with_saved_listing_keeps_bound_line_last") {
        return;
    }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "a/other".into()];
    repo.edit("a/src.py", "2");
    repo.store.save_inventory_needing("py:a/other", "cached", &[Row::new(WT, "a/src.py", "2")], &[], &[], None).unwrap();
    repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
    repo.placement_errors.insert("cargo".into(), cjin_ting::TingError::Stopped(cjin_ting::StopKind::Told, "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.".into()));
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"], "{text}");
    assert_eq!(proved.listings_saved, 1, "{text}");
    assert_eq!(proved.launched, 0, "{text}");
    assert_eq!(report.exit, 5, "{text}");
    assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Bound, cjin_report::StopKind::Told]), "{text}");
    let bound = report.stop_line.as_deref().unwrap_or("");
    assert!(bound.starts_with("the bound passed") && bound.contains("roots not listed: py:a/other"), "{text}");
    let told = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    assert!(stand_ins::in_order(&text, &[told, bound]), "{text}");
    assert_eq!(text.lines().last(), Some(bound), "{text}");
}

macro_rules! placement_bound_rows {
    ($($name:ident: $saved_widened:expr, $placed_outcome:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if ran_in_child(stringify!($name)) {
                return;
            }
            let mut repo = Repo::new();
            let placed = "py:a/test_one.py::test_one";
            let widened = "py:a/test_three.py::test_three";
            repo.cargo_roots.clear();
            repo.outcomes.retain(|test, _| test == placed || test == widened);
            repo.inline.insert(widened.into(), "a/".into());
            repo.edit("a/src.py", "2");
            let rows = [Row::new(WT, "a/src.py", "2")];
            for test in [placed].into_iter().chain($saved_widened.then_some(widened)) {
                repo.store.save_run(&SavedRun {
                    test, key: "stored", rows: &rows, duration_ms: 1, platform: "test",
                    outcome: if test == placed { $placed_outcome } else { "pass" }, output: "", caller: "prove", reason: None, group: None,
                }).unwrap();
            }
            repo.bound_at_placement = true;
            repo.placement_error = Some(stand_ins::ting_cut());
            let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(proved.listings_saved, 1, "{}", report.text());
            assert_eq!(proved.launched, 0, "{}", report.text());
            assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);
            assert!(report.findings.iter().any(|line| line.contains("Ting could not place") && line.contains(widened)), "{}", report.text());
            assert!(!report.left_out.iter().any(|(test, _)| test == widened), "{}", report.text());
            assert!(report.answered.iter().any(|(case, answer)| case.id == placed && answer.outcome == $placed_outcome), "{}", report.text());
            assert!(report.text().contains(&format!("answered {} {placed}", $placed_outcome)), "{}", report.text());
            assert_eq!(report.answered.iter().any(|(case, answer)| case.id == widened && answer.outcome == "pass"), $saved_widened, "{}", report.text());
            if $saved_widened {
                assert_eq!(report.exit, if $placed_outcome == "fail" { 1 } else { 0 }, "{}", report.text());
                if $placed_outcome == "fail" {
                    assert!(report.stop_line.is_some(), "{}", report.text());
                    let line = report.stop_line.as_deref().unwrap();
                    assert!(line.contains("answered fail") && line.contains(placed), "{}", report.text());
                    assert_eq!(report.text().lines().last(), Some(line), "{}", report.text());
                }
                assert!(!report.stop_kind.contains(&cjin_report::StopKind::Bound), "{}", report.text());
                assert!(!report.text().contains("the bound passed"), "{}", report.text());
                assert!(!report.text().lines().any(|line| line.starts_with("the bound passed")), "{}", report.text());
                assert!(!report.findings.iter().any(|line| line.starts_with("the bound passed")), "{}", report.text());
                assert!(!report.refusal.as_deref().is_some_and(|line| line.starts_with("the bound passed")), "{}", report.text());
            } else {
                assert_eq!(report.exit, 5, "{}", report.text());
                let line = report.stop_line.as_deref().unwrap_or("");
                assert!(line.starts_with("the bound passed") && line.contains("tests left: py:a/test_three.py::test_three (1)"), "{}", report.text());
                assert!(!line.contains("roots not listed"), "{}", report.text());
            }
        })+
    };
}

placement_bound_rows! {
    placement_bound_after_all_selected_tests_answered: true, "pass",
    placement_bound_after_selected_failure_answered: true, "fail",
    placement_bound_leaves_a_widened_test_unfinished: false, "pass",
}
