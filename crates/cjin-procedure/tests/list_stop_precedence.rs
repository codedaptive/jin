// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_procedure::{Ask, DefaultBase, Proved, Runners, World};
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, StopKind, TestRun};
use cjin_store::{Observations, SavedRun};
use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};
use stand_ins::Repo;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc};
use std::time::Duration;

struct ToldListing<'a> {
    inner: &'a dyn Runners,
    stopped: &'a AtomicBool,
}

impl Runners for ToldListing<'_> {
    fn runner(&self, _: &str) -> &dyn Runner { self }
}

impl Runner for ToldListing<'_> {
    fn list(&self, config: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        if root != "b" {
            return self.inner.runner(&config.kind).list(config, root);
        }
        self.stopped.store(true, Ordering::SeqCst);
        cjin_runner::request_stop();
        cjin_runner::note_run_end();
        Err(ListingError::Pending {
            message: cjin_runner::told_to_stop("py:b listing"), tracer_reason: None, tests: vec![], stop: Some(StopKind::Ended), faults: vec![],
            unkept: None,
        })
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.runner("pytest").stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

struct BoundReach<'a> {
    inner: &'a dyn Ting,
    stopped: &'a AtomicBool,
}

impl Ting for BoundReach<'_> {
    fn test_files(&self, left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        self.inner.test_files(left_out)
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        if self.stopped.load(Ordering::SeqCst) {
            return Err(stand_ins::ting_cut());
        }
        self.inner.reach(changed)
    }

    fn passage(&self, test: &str, paths: &[String]) -> Result<Passage, TingError> {
        self.inner.passage(test, paths)
    }
}

#[test]
fn told_listing_then_cut_reach_names_bound_work_before_told_line() {
    if std::env::var_os("CJIN_PRECEDENCE_CUT_REACH_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "told_listing_then_cut_reach_names_bound_work_before_told_line", "--nocapture"])
            .env("CJIN_PRECEDENCE_CUT_REACH_CHILD", "1")
            .output().unwrap();
        assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        return;
    }
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || id == "py:a/test_three.py::test_three");
    repo.edit("a/src.py", "2");
    repo.edit("a/extra.py", "2");
    repo.edit("b/src.py", "2");
    let stopped = AtomicBool::new(false);
    repo.with_fits(|_| !stopped.load(Ordering::SeqCst), |world| {
        let runners = ToldListing { inner: world.runners, stopped: &stopped };
        let ting = BoundReach { inner: world.ting, stopped: &stopped };
        let world = World { runners: &runners, ting: &ting, ..*world };
        let ask = Ask { level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(), include_ignored: false,
            plan: false, full: true, because: "asked".into(), jobs: 1, default_base: DefaultBase::None };
        let mut report = Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        let text = report.text();
        assert_eq!(report.exit, 5, "{result:?}: {text}");
        let bound: Vec<_> = text.lines().filter(|line| line.starts_with("finding: the bound passed")).collect();
        assert_eq!(bound.len(), 1, "{text}");
        assert!(bound[0].contains("roots not listed: py:b"), "{text}");
        let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", world.top.display());
        assert!(!bound[0].contains(&wait), "{text}");
        let last = text.lines().last().unwrap_or("");
        assert!(last.starts_with("Jin was told to stop"), "{text}");
        assert_eq!(report.stop_line.as_deref(), Some(last), "{text}");
        assert!(text.find(bound[0]).unwrap() < text.rfind(last).unwrap(), "{text}");
        assert!(!report.pending.is_empty(), "{text}");
        assert!(report.bound_left.tests.is_empty(), "{text}");
        assert_eq!(report.bound_left.roots, ["py:b"], "{text}");
    });
}

#[test]
fn told_listing_then_cut_reach_with_kept_inventory_names_zero_runs_once() {
    if std::env::var_os("CJIN_PRECEDENCE_KEPT_CUT_REACH_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "told_listing_then_cut_reach_with_kept_inventory_names_zero_runs_once", "--nocapture"])
            .env("CJIN_PRECEDENCE_KEPT_CUT_REACH_CHILD", "1")
            .output().unwrap();
        assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        return;
    }
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || id == "py:a/test_three.py::test_three");
    repo.edit("a/src.py", "2");
    repo.edit("a/extra.py", "2");
    repo.edit("b/src.py", "2");
    let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py", "a/test_three.py"]);
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "cached",
        &[Row::new(WT, "a/src.py", "2"), Row::new(WT, "a/extra.py", "2")],
        &tests, &[], None, &test_files).unwrap();
    let stopped = AtomicBool::new(false);
    repo.with_fits(|_| !stopped.load(Ordering::SeqCst), |world| {
        let runners = ToldListing { inner: world.runners, stopped: &stopped };
        let ting = BoundReach { inner: world.ting, stopped: &stopped };
        let world = World { runners: &runners, ting: &ting, ..*world };
        let ask = Ask { level: "zut".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(), include_ignored: false,
            plan: false, full: true, because: "asked".into(), jobs: 1, default_base: DefaultBase::None };
        let mut report = Report::default();
        let (proved, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        let text = report.text();
        assert!(!repo.listed.lock().unwrap().iter().any(|root| root == "py:a"), "{result:?}: {text}");
        assert_eq!(proved.listings_saved, 0, "{result:?}: {text}");
        assert_eq!(proved.launched, 0, "{result:?}: {text}");
        assert_eq!(report.exit, 5, "{result:?}: {text}");
        let bound: Vec<_> = text.lines().filter(|line| line.starts_with("finding: the bound passed")).collect();
        assert_eq!(bound.len(), 1, "{text}");
        assert!(bound[0].contains("0 test runs started"), "{text}");
        assert_eq!(text.matches("0 test runs started").count(), 1, "{text}");
        assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
        assert!(text.lines().last().unwrap_or("").starts_with("Jin was told to stop"), "{text}");
    });
}

#[test]
fn bound_before_classification_fault() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("py:b".into());
    repo.file_of_error_after_listing = Some(("py:b".into(), stand_ins::id("a/test_one.py"),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, true);
    let text = report.text();
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{text}");
    let fault = text.find("tool fault: tool-failed; slower path: retry placement").unwrap_or_else(|| panic!("{text}"));
    let last = text.lines().last().unwrap_or("");
    assert!(last.starts_with("the bound passed"), "{text}");
    assert!(fault < text.rfind(last).unwrap(), "{text}");
}

#[test]
fn partial_classification_keeps_its_root_listed_and_names_its_pick_left() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/data.json", "1");
    repo.base = repo.states.clone();
    let picked = stand_ins::id("a/test_three.py");
    repo.store.save_run(&SavedRun {
        test: &picked, key: "stored", rows: &[Row::new(WT, "a/data.json", "1")], duration_ms: Some(1),
        platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.edit("a/data.json", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("py:b".into());
    repo.file_of_error_after_listing = Some(("py:b".into(), picked.clone(),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    let bound = text.lines().find(|line| line.starts_with("the bound passed"))
        .unwrap_or_else(|| panic!("{result:?}: {text}"));
    let roots = bound.split_once("roots not listed: ").unwrap_or_else(|| panic!("{text}")).1;
    assert!(!roots.split([';', '.']).next().unwrap_or("").split(", ").any(|root| root == "py:a"), "{text}");
    assert!(report.pending.iter().any(|(case, _)| case.id == picked), "{text}");
    assert!(bound.contains("tests left: ") && bound.contains(&picked), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains(&picked)
        && (line.contains("no listing names it now") || line.contains("dropped from the picks"))), "{text}");
}

#[test]
fn bound_cut_keeps_unclassified_uncertain_target_pick_pending() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.cargo_roots.push("b".into());
    repo.edit("a/outside.py", "1");
    repo.edit("a/src/uncertain.rs", "1");
    repo.declared.push(("a/src/uncertain.rs".into(), "zut".into()));
    repo.reaches.insert("a/outside.py".into(), vec!["a/src/uncertain.rs".into()]);
    repo.uncertain.push("a/src/uncertain.rs".into());
    let picked = "rs:a/unit/a::uncertain";
    repo.outcomes.insert(picked.into(), "pass".into());
    repo.inline.insert(picked.into(), "a/src/".into());
    repo.compiled.insert(picked.into(), vec!["a/src/uncertain.rs".into()]);
    repo.base = repo.states.clone();
    repo.edit("a/outside.py", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("rs:b".into());
    repo.file_of_error_after_listing = Some(("rs:b".into(), picked.into(),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert!(report.pending.iter().any(|(case, _)| case.id == picked), "{text}");
    let bound = text.lines().last().unwrap_or("");
    assert!(bound.starts_with("the bound passed") && bound.contains("tests left: ") && bound.contains(picked), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains(picked) && line.contains("dropped")), "{text}");
}

#[test]
fn bound_cut_keeps_unclassified_cargo_unit_test_pending() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.cargo_roots.push("b".into());
    repo.edit("a/src/lib.rs", "1");
    repo.declared.push(("a/src/lib.rs".into(), "zut".into()));
    let picked = "rs:a/unit/a::works";
    repo.outcomes.insert(picked.into(), "pass".into());
    repo.inline.insert(picked.into(), "a/src/".into());
    repo.base = repo.states.clone();
    repo.edit("a/src/lib.rs", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("rs:b".into());
    repo.file_of_error_after_listing = Some(("rs:b".into(), picked.into(),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert!(report.pending.iter().any(|(case, _)| case.id == picked), "{text}");
    let bound = text.lines().last().unwrap_or("");
    assert!(bound.starts_with("the bound passed") && bound.contains("tests left: ") && bound.contains(picked), "{text}");
    let roots = bound.split_once("roots not listed: ").unwrap_or_else(|| panic!("{text}")).1;
    assert!(!roots.split([';', '.']).next().unwrap_or("").split(", ").any(|root| root == "rs:a"), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains(picked)
        && (line.contains("no listing names it now") || line.contains("dropped from the picks"))), "{text}");
}

fn assert_bound_while_placing_sole_root(report: &Report, proved: &Proved) {
    let text = report.text();
    assert_eq!(report.exit, 4, "{text}");
    assert!(text.lines().last().unwrap_or("").starts_with("tool fault: no-progress;"), "{text}");
    assert_eq!((proved.launched, proved.listings_saved), (0, 0), "{text}");
    assert_eq!(report.bound_left.roots, ["py:a"], "{text}");
    assert!(report.bound_left.tests.is_empty() && report.pending.is_empty(), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("Jin was told to stop")), "{text}");
}

macro_rules! listing_placement_stop {
    ($($name:ident: $bound:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            repo.edit("a/src.py", "2");
            let picked = stand_ins::id("a/test_one.py");
            let error = if $bound {
                RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text("a placement", Duration::ZERO, true, ""))
            } else {
                RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())
            };
            repo.file_of_error_after_listing = Some(("py:a".into(), picked.clone(), error));

            let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
            let text = report.text();
            assert!(result.is_ok(), "{result:?}: {text}");
            if $bound {
                assert_bound_while_placing_sole_root(&report, &proved);
            } else {
                assert_eq!(report.exit, 4, "{text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "listing-incomplete"), "{text}");
                assert!(!report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{text}");
                assert!(text.contains(&picked) && text.contains("placement failed"), "{text}");
                assert!(report.pending.is_empty(), "{text}");
                assert_eq!((proved.launched, proved.listings_saved), (0, 0), "{text}");
            }
        })+
    };
}

listing_placement_stop! {
    bound_during_listing_placement: true,
    fault_during_listing_placement: false,
}

macro_rules! classification_ting_wait {
    ($($name:ident: $listing_cut:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            repo.edit("a/src.py", "2");
            let root = if $listing_cut {
                repo.edit("b/src.py", "2");
                repo.bounded_listings.push("py:b".into());
                "py:b"
            } else {
                "py:a"
            };
            let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said no state.", repo.top().display());
            repo.file_of_error_after_listing = Some((root.into(), stand_ins::id("a/test_one.py"), RunFault::Stopped(StopKind::Bound, format!("ting:{wait}"))));

            let (report, proved, result) = repo.prove_carried("zut", if $listing_cut { None } else { Some("a") }, false, false);
            let text = report.text();
            assert_eq!(text.matches(&wait).count(), 1, "{text}");
            if $listing_cut {
                assert_eq!(report.exit, 5, "{result:?}: {text}");
                assert!(text.lines().last().unwrap_or("").starts_with("the bound passed"), "{text}");
            } else {
                assert!(result.is_ok(), "{result:?}: {text}");
                assert_bound_while_placing_sole_root(&report, &proved);
            }
        })+
    };
}

classification_ting_wait! {
    ting_wait_during_listing_placement: false,
    ting_wait_after_listing_bound: true,
}

#[test]
fn build_failure_outranks_classification_fault_without_listing_cut() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.broken.push("py:b".into());
    let picked = stand_ins::id("a/test_one.py");
    repo.file_of_error_after_listing = Some(("py:b".into(), picked.clone(),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    assert!(matches!(&result, Err(RunFault::Failed(error)) if error.starts_with("1:") && error.contains("b does not compile")), "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "tool-failed"), "{text}");
    assert!(text.contains("tool fault: tool-failed; slower path: retry placement"), "{text}");
    assert!(report.pending.iter().any(|(case, _)| case.id == picked), "{text}");
}

#[test]
fn pend_fault_keeps_folder_test_built_from_outside_target_pending() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.roots = ["a", "b"].map(String::from).to_vec();
    repo.cargo_roots = ["b", "b/late"].map(String::from).to_vec();
    for file in ["a/data.json", "b/pkg/sub/unit.rs", "b/gen/shared.rs", "b/late/test_cut.py"] {
        repo.edit(file, "1");
    }
    repo.declared.push(("b/late/test_cut.py".into(), "zut".into()));
    repo.outcomes.insert(stand_ins::id("b/late/test_cut.py"), "pass".into());
    repo.reaches.insert("b/gen/shared.rs".into(), vec!["b/late/test_cut.py".into()]);
    let folder_test = "rs:b/unit/b::folder_case";
    repo.outcomes.insert(folder_test.into(), "pass".into());
    repo.inline.insert(folder_test.into(), "b/pkg/sub/".into());
    repo.holders.insert(folder_test.into(), "b/test_b.py".into());
    repo.compiled.insert(folder_test.into(), vec!["b/gen/shared.rs".into()]);
    repo.base = repo.states.clone();
    let missing = "py:a/test_three.py::test_missing";
    repo.store.save_run(&SavedRun {
        test: missing, key: "stored", rows: &[Row::new(WT, "a/data.json", "1")], duration_ms: Some(1),
        platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.edit("a/data.json", "2");
    repo.edit("b/gen/shared.rs", "2");
    repo.bounded_listings.push("rs:b/late".into());
    repo.file_of_error_after_listing = Some(("rs:b/late".into(), missing.into(),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{text}");
    assert!(report.pending.iter().any(|(case, _)| case.id == folder_test), "{text}");
    let bound = text.lines().last().unwrap_or("");
    assert!(bound.starts_with("the bound passed") && bound.contains("tests left: ") && bound.contains(folder_test), "{text}");
    let roots = bound.split_once("roots not listed: ").unwrap_or_else(|| panic!("{text}")).1;
    let roots = roots.split([';', '.']).next().unwrap_or("").split(", ").collect::<Vec<_>>();
    assert!(roots.contains(&"rs:b/late") && !roots.contains(&"rs:b"), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains(folder_test) && line.contains("dropped")), "{text}");
}

#[test]
fn pend_fault_in_first_selection_keeps_second_selection_pending() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.roots = ["a", "b", "b/late"].map(String::from).to_vec();
    repo.edit("a/data.json", "1");
    repo.edit("b/late/test_cut.py", "1");
    repo.declared.push(("b/late/test_cut.py".into(), "zut".into()));
    repo.outcomes.insert(stand_ins::id("b/late/test_cut.py"), "pass".into());
    repo.reaches.insert("b/src.py".into(), vec!["b/test_b.py".into(), "b/late/test_cut.py".into()]);
    repo.base = repo.states.clone();
    let missing = "py:a/test_three.py::test_missing";
    repo.store.save_run(&SavedRun {
        test: missing, key: "stored", rows: &[Row::new(WT, "a/data.json", "1")], duration_ms: Some(1),
        platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.edit("a/data.json", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("py:b/late".into());
    repo.file_of_error_after_listing = Some(("py:b/late".into(), missing.into(),
        RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())));

    let (report, _, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{text}");
    let picked = stand_ins::id("b/test_b.py");
    assert!(report.pending.iter().any(|(case, _)| case.id == picked), "{text}");
    let bound = text.lines().last().unwrap_or("");
    assert!(bound.starts_with("the bound passed") && bound.contains("tests left: ") && bound.contains(&picked), "{text}");
    let roots = bound.split_once("roots not listed: ").unwrap_or_else(|| panic!("{text}")).1;
    let roots = roots.split([';', '.']).next().unwrap_or("").split(", ").collect::<Vec<_>>();
    assert!(roots.contains(&"py:b/late") && !roots.contains(&"py:a") && !roots.contains(&"py:b"), "{text}");
}

macro_rules! pend_after_listing_cut {
    ($($name:ident: $cut:literal, $early:literal, $pend_bound:expr, $time:expr, $exit:expr, $last:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            repo.edit("a/data.json", "1");
            if $early != "none" {
                repo.roots = ["a", "b", "b/late"].map(String::from).to_vec();
                repo.edit("b/late/test_cut.py", "1");
                repo.declared.push(("b/late/test_cut.py".into(), "zut".into()));
                repo.outcomes.insert(stand_ins::id("b/late/test_cut.py"), "pass".into());
                repo.reaches.insert("b/src.py".into(), vec!["b/test_b.py".into(), "b/late/test_cut.py".into()]);
            }
            repo.base = repo.states.clone();
            let missing = "py:a/test_three.py::test_missing";
            repo.store.save_run(&SavedRun {
                test: missing, key: "stored", rows: &[Row::new(WT, "a/data.json", "1")], duration_ms: Some(1),
                platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
            }, &[]).unwrap();
            repo.edit("a/data.json", "2");
            repo.edit("b/src.py", "2");
            let cut_root = if $early == "none" { "py:b" } else { "py:b/late" };
            if $early == "fault" { repo.faulting.push("py:b".into()); }
            if $early == "broken" { repo.broken.push("py:b".into()); }
            if $cut == "bound" { repo.bounded_listings.push(cut_root.into()); }
            else { repo.stopping.push(cut_root.into()); }
            let error = if $pend_bound {
                RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text("a placement", Duration::ZERO, true, ""))
            } else {
                RunFault::Failed("4:placement failed\ntool fault: tool-failed; slower path: retry placement".into())
            };
            let clock = Arc::new(AtomicU64::new(0));
            repo.file_of_error_after_listing = Some((cut_root.into(), missing.into(), error));
            repo.file_of_error_clock = Some((clock.clone(), $time));
            let (report, result) = repo.with_world(|world| {
                let ask = cjin_procedure::Ask {
                    level: "rit".into(), zone: None, base: "HEAD".into(), commit: "HEAD".into(), include_ignored: false,
                    plan: false, full: false, because: "asked".into(), jobs: 1,
                    default_base: cjin_procedure::DefaultBase::None,
                };
                let mut report = cjin_report::Report::default();
                let (_, result) = cjin_procedure::prove_on_clock(world, &repo.store, None, &ask, &mut report,
                    &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
                (report, result)
            });
            let text = report.text();
            if $early != "none" {
                assert!(text.contains("b/late listing was stopped"), "{result:?}: {text}");
            }
            assert_eq!(report.exit, $exit, "{result:?}: {text}");
            if $early == "broken" {
                assert_eq!(report.stop_line.as_deref(), Some("b does not compile"), "{text}");
            }
            let last = text.lines().last().unwrap_or("");
            assert!(last.starts_with($last), "{text}");
            let last_at = text.rfind(last).unwrap();
            let cut = if $cut == "bound" { "the bound passed" } else { "Jin was told to stop" };
            if !last.starts_with(cut) {
                let at = text.lines().position(|line| line.strip_prefix("finding: ").unwrap_or(line).starts_with(cut))
                    .unwrap_or_else(|| panic!("{text}"));
                assert!(at < text.lines().count() - 1, "{text}");
            }
            if $pend_bound {
                let at = text.find("the bound passed").unwrap_or_else(|| panic!("{text}"));
                assert!(at < last_at, "{text}");
            } else {
                assert!(report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{text}");
                let at = text.find("tool fault: tool-failed; slower path: retry placement").unwrap_or_else(|| panic!("{text}"));
                assert!(at < last_at, "{text}");
            }
            if $early == "fault" {
                assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{text}");
            }
        })+
    };
}

pend_after_listing_cut! {
    bound_before_late_pend_fault: "bound", "none", false, 1, 5, "the bound passed",
    bound_at_pend_fault: "bound", "none", false, 0, 5, "the bound passed",
    told_before_pend_bound: "told", "none", true, 1, 5, "Jin was told to stop",
    broken_before_bound_and_late_pend_fault: "bound", "broken", false, 1, 1, "b does not compile",
    told_before_late_pend_fault: "told", "none", false, 1, 5, "Jin was told to stop",
    told_at_pend_fault: "told", "none", false, 0, 5, "Jin was told to stop",
    early_fault_before_told_and_late_pend_fault: "told", "fault", false, 1, 4, "tool fault: listing-timeout; slower path:",
}

#[test]
fn told_stop_before_kept_failed_listing_ends_on_told_line() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (tests, test_files) = stand_ins::py_listing(&["b/test_b.py"]);
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:b", "cached",
        &[Row::new(WT, "b/src.py", "2")], &tests, &[], None, &test_files).unwrap();
    cjin_procedure::remember_listing(&repo.store, &cjin_repo::FileStates(repo.states.clone()), "py:b", Some("b cannot be listed")).unwrap();
    repo.stopping.push("py:a".into());

    let (report, _, result) = repo.prove_carried("rit", None, false, true);
    let text = report.text();
    assert_eq!(repo.listed.lock().unwrap().first().map(String::as_str), Some("py:a"), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{result:?}: {text}");
    assert_eq!(text.lines().last(), Some("Jin was told to stop; it ended 0 runs and launched nothing more."), "{text}");
    assert!(!text.lines().any(|line| line.contains("last listing of py:b failed")), "{text}");
    assert!(!report.stop_kind.contains(&cjin_report::StopKind::Listing), "{text}");
}

fn fatal_and_told_after_kept_failure(source: &str) -> (Report, Result<(), RunFault>) {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "cached",
        &[Row::new(WT, "a/src.py", "2")], &tests, &[], None, &test_files).unwrap();
    cjin_store::Inventories::save_failed_inventory(&repo.store, source, "failure",
        &[Row::new(WT, "a/src.py", "2")], "a cannot be listed").unwrap();
    cjin_procedure::remember_listing(&repo.store, &cjin_repo::FileStates(repo.states.clone()), source, Some("a cannot be listed")).unwrap();
    repo.broken.push("1:py:b".into());
    repo.stopping.push("py:top".into());

    let (report, _, result) = repo.prove_carried("rit", None, false, true);
    let text = report.text();
    assert_eq!(*repo.listed.lock().unwrap(), ["py:b", "py:top"], "{result:?}: {text}");
    assert_eq!(report.exit, 1, "{result:?}: {text}");
    assert_eq!(text.matches("b does not compile").count(), 1, "{text}");
    assert!(!report.findings.iter().any(|line| line.contains("last listing of py:b failed")), "{text}");
    assert_eq!(text.matches("Jin was told to stop; it ended 0 runs and launched nothing more.").count(), 1, "{text}");
    (report, result)
}

#[test]
fn replayed_listing_before_fatal_and_told_stop_returns_the_first_failure() {
    let (mut report, result) = fatal_and_told_after_kept_failure("py:a");
    let text = report.text();
    assert!(matches!(&result, Err(cjin_runner::RunFault::Failed(message)) if message == "1:a cannot be listed"), "{result:?}: {text}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:b: 1:b does not compile").count(), 1, "{text}");
    cjin_procedure::result_stop(&mut report, stand_ins::failed(result).strip_prefix("1:").unwrap());
    let text = report.text();
    assert_eq!(text.lines().last(), Some("a cannot be listed"), "{text}");
    assert_eq!(text.matches("a cannot be listed").count(), 1, "{text}");
}

#[test]
fn kept_listing_before_fatal_and_told_stop_ends_on_kept_root() {
    let (report, result) = fatal_and_told_after_kept_failure("py:a/test_one.py");
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    let lines: Vec<_> = text.lines().collect();
    let root = "zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (a cannot be listed). Fix what stopped it, then prove.";
    assert_eq!(lines.last().copied(), Some(root), "{result:?}: {text}");
    assert_eq!(text.matches(root).count(), 1, "{text}");
    assert_eq!(text.matches("a cannot be listed").count(), 1, "{text}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "b does not compile").count(), 1, "{text}");
    assert!(lines.iter().position(|line| line.contains("Jin was told to stop; ")).is_some_and(|index| index < lines.len() - 1), "{text}");
}

macro_rules! earlier_listing_fault {
    ($($name:ident: $told:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            repo.edit("a/src.py", "2");
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
            if $told {
                repo.stopping.push("py:top".into());
            } else {
                repo.bounded_listings.push("py:top".into());
            }

            let (report, _, result) = repo.prove_carried("rit", None, false, true);
            let text = report.text();
            assert_eq!(report.exit, 4, "{result:?}: {text}");
            assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{text}");
            let ending = if $told { "Jin was told to stop" } else { "the bound passed" };
            let cut = text.lines().position(|line| line.starts_with(ending)).unwrap_or_else(|| panic!("{text}"));
            let fault = text.lines().enumerate().filter(|(_, line)| line.starts_with("tool fault: listing-timeout; slower path:"))
                .map(|(index, _)| index).last().unwrap_or_else(|| panic!("{text}"));
            assert!(cut < fault, "{text}");
            assert!(text.lines().last().unwrap_or("").starts_with("tool fault: listing-timeout; slower path:"), "{text}");
        })+
    };
}

earlier_listing_fault! {
    listing_fault_before_bound: false,
    listing_fault_before_told_stop: true,
}
