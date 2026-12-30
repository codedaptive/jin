// codechi:test zit
mod stand_ins;

use cjin_config::{settings_from_named, PlaceRead};
use cjin_procedure::{Ask, DefaultBase, World};
use cjin_report::Report;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher};
use cjin_store::{CallKind, CallStart, History, Inventories, Observations, Receipts};
use stand_ins::Repo;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

struct ScriptedWatcher {
    judgment: WatchJudgment,
    reports: Vec<WatchReport>,
    deadlines: std::sync::Mutex<Vec<Instant>>,
}

impl Watcher for ScriptedWatcher {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { Ok(()) }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { RunWatchReports::Table(Vec::new()) }
    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> {
        self.deadlines.lock().unwrap().push(deadline);
        self.reports.clone()
    }
}

impl WatchJudge for ScriptedWatcher {
    fn judge(&self, _: (SystemTime, Instant), reads: &[Row], _: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        if let WatchJudgment::Changed(path) = &self.judgment {
            if !self.reports.is_empty() && (!reports.iter().any(|report| matches!(report, WatchReport::Written { path: written, .. } if written == path))
                || !reads.iter().any(|row| Path::new(&row.name) == path)) {
                return WatchJudgment::Kept;
            }
        }
        self.judgment.clone()
    }
}

struct QuietWatcher(WatchMode);

impl Watcher for QuietWatcher {
    fn mode(&self) -> WatchMode { self.0 }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { Ok(()) }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { RunWatchReports::Table(Vec::new()) }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { Vec::new() }
}

impl WatchJudge for QuietWatcher {
    fn judge(&self, _: (SystemTime, Instant), _: &[Row], _: &RunEvidence, _: &[WatchReport]) -> WatchJudgment {
        WatchJudgment::Kept
    }
}

macro_rules! settlement_cases {
    ($( $name:ident: ($settings:literal, $mode:expr) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.materialise();
            repo.store.start_call(&CallStart {
                pid: 1, started_ms: 1, folder: repo.top().to_path_buf(), commit: None, kind: CallKind::Prove,
            }).unwrap();
            let mut report = Report::default();
            let (proved, result) = repo.with_world(|world| {
                let mut config = world.config.clone();
                config.watch = settings_from_named(PlaceRead::Text($settings.into()), Path::new("jin.toml")).unwrap().watch;
                let world = World { config: &config, ..*world };
                let _watcher = QuietWatcher($mode);
                let ask = Ask {
                    include_ignored: false, level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
                    commit: "HEAD".into(), plan: false, full: true, because: "asked".into(), jobs: 1,
                    default_base: DefaultBase::None,
                };
                let judge: Option<&dyn WatchJudge> = match $mode {
                    WatchMode::Files | WatchMode::Directories => Some(&_watcher),
                    WatchMode::Off | WatchMode::Legacy => None,
                };
                cjin_procedure::prove_on_clock(&world, &repo.store, judge, &ask, &mut report, &|| Duration::ZERO)
            });
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            for test in ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"] {
                assert!(report.ran.iter().any(|run| run.case.id == test), "missing {test}: {}", report.text());
                assert!(!repo.store.observations_of(&[test.into()]).unwrap().is_empty(), "result not kept for {test}: {}", report.text());
            }
            assert!(repo.store.inventories_of("py:a").unwrap().iter().any(|inventory| {
                inventory.tests.iter().any(|test| test == "py:a/test_one.py::test_one")
            }), "listing not kept: {}", report.text());
            assert!(proved.listings_saved > 0, "settled listing not counted: {}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "receipt not kept: {}", report.text());
        }
    )+};
}

settlement_cases! {
    watch_settlement_quiet_files: ("[watch]\nmode='files'\nsettle_ms=0\n", WatchMode::Files),
    watch_settlement_quiet_directories: ("[watch]\nmode='directories'\nsettle_ms=0\n", WatchMode::Directories),
    watch_settlement_off: ("watch=false\n", WatchMode::Off),
    watch_settlement_legacy: ("watch=true\n", WatchMode::Legacy),
}

fn prove_watched_tree_with(repo: &Repo, watcher: &dyn WatchJudge) -> (Report, Result<(), cjin_runner::RunFault>) {
    repo.store.start_call(&CallStart {
        pid: 1, started_ms: 1, folder: repo.top().to_path_buf(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    let mut report = Report::default();
    let (_, result) = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.watch = settings_from_named(
            PlaceRead::Text("[watch]\nmode='files'\nsettle_ms=0\n".into()), Path::new("jin.toml"),
        ).unwrap().watch;
        let world = World { config: &config, ..*world };
        let ask = Ask {
            include_ignored: false, level: "rit".into(), zone: None, base: "HEAD".into(),
            commit: "HEAD".into(), plan: false, full: true, because: "asked".into(), jobs: 1,
            default_base: DefaultBase::None,
        };
        cjin_procedure::prove_on_clock(
            &world, &repo.store, Some(watcher), &ask, &mut report, &|| Duration::ZERO,
        )
    });
    (report, result)
}

fn prove_watched_tree(repo: &Repo) -> (Report, Result<(), cjin_runner::RunFault>) {
    prove_watched_tree_with(repo, &QuietWatcher(WatchMode::Files))
}

fn prove_scripted(repo: &Repo, watcher: &dyn WatchJudge, plan: bool) -> (Report, Result<(), cjin_runner::RunFault>, Vec<String>) {
    repo.store.start_call(&CallStart {
        pid: 1, started_ms: 1, folder: repo.top().to_path_buf(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    let store = stand_ins::counting::Counting::new(&repo.store);
    let mut report = Report::default();
    let (_, result) = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.watch = settings_from_named(
            PlaceRead::Text("[watch]\nmode='files'\nsettle_ms=0\n".into()), Path::new("jin.toml"),
        ).unwrap().watch;
        let world = World { config: &config, store: &store, ..*world };
        let ask = Ask {
            include_ignored: false, level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
            commit: "HEAD".into(), plan, full: true, because: "asked".into(), jobs: 1,
            default_base: DefaultBase::None,
        };
        cjin_procedure::prove_on_clock(&world, &repo.store, Some(watcher), &ask, &mut report, &|| Duration::ZERO)
    });
    (report, result, store.into_writes())
}

macro_rules! withdrawal_cases {
    ($($name:ident: ($judgment:expr, $lost:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.materialise();
            let watcher = ScriptedWatcher { judgment: $judgment, reports: vec![], deadlines: Default::default() };
            let (report, result, _) = prove_scripted(&repo, &watcher, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(report.exit, 5, "{}", report.text());
            assert!(report.faults.is_empty(), "{:?}", report.faults);
            assert!(!report.ran.is_empty(), "{}", report.text());
            assert!(repo.store.observations_of(&["py:a/test_one.py::test_one".into()]).unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
            if $lost {
                assert!(!repo.listed.lock().unwrap().is_empty());
                assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
            }
            assert_eq!(watcher.deadlines.lock().unwrap().len(), 1);
            let said = if $lost { "lost reports of changes during the run" } else { "a/src.py changed while " };
            let lines: Vec<_> = report.findings.iter().filter(|line| line.contains(said)).collect();
            for test in ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"] {
                assert!(lines.iter().any(|line| line.contains(test)), "{test}: {:?}", report.findings);
            }
            if $lost {
                assert!(lines.iter().all(|line| !line.contains("a/src.py")), "{lines:?}");
            }
            assert!(report.text().contains(said), "{}", report.text());
        }
    )+};
}

withdrawal_cases! {
    watch_settlement_changed_withdraws_result: (WatchJudgment::Changed(PathBuf::from("a/src.py")), false),
    watch_settlement_lost_withdraws_result: (WatchJudgment::Lost, true),
}

macro_rules! spoiled_listing_cases {
    ($($name:ident: $path:literal),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            repo.ignored = repo.outcomes.keys().cloned().collect();
            repo.materialise();
            let path = PathBuf::from($path);
            let watcher = ScriptedWatcher {
                judgment: WatchJudgment::Changed(path.clone()),
                reports: vec![WatchReport::Written { received: Instant::now(), path }],
                deadlines: Default::default(),
            };
            let (report, result, _) = prove_scripted(&repo, &watcher, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert!(!repo.listed.lock().unwrap().is_empty());
            assert!(report.ran.is_empty(), "{}", report.text());
            assert_eq!(report.exit, 5, "{}", report.text());
            assert!(report.faults.is_empty(), "{:?}", report.faults);
            assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
            let line = report.unkept_line.as_deref().unwrap();
            assert!(line.starts_with(concat!("py:a: ", $path, " ")), "{line}");
        }
    )+};
}

spoiled_listing_cases! {
    watch_settlement_listing_folder_changed: "a",
    watch_settlement_listing_read_changed: "a/test_one.py",
}

#[test]
fn watch_settlement_spoiled_listing_keeps_independent_zone_receipt() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.materialise();
    let path = PathBuf::from("a/test_one.py");
    let watcher = ScriptedWatcher {
        judgment: WatchJudgment::Changed(path.clone()),
        reports: vec![WatchReport::Written { received: Instant::now(), path }],
        deadlines: Default::default(),
    };
    let (report, result) = prove_watched_tree_with(&repo, &watcher);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 5, "{}", report.text());
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty(), "{}", report.text());
    assert!(!repo.store.inventories_of("py:b").unwrap().is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:b", "zut").unwrap().is_some(), "{}", report.text());
    assert!(repo.store.latest_receipt("repo", "rit").unwrap().is_none(), "{}", report.text());
}

macro_rules! parent_result_cases {
    ($($name:ident: $changed:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            let child = stand_ins::id("a/test_one.py");
            let parent = stand_ins::id("top/test_all.py");
            repo.cargo_roots.clear();
            repo.reads.insert(child.clone(), vec!["a/src.py".into()]);
            repo.reads.insert(parent.clone(), vec!["Makefile".into()]);
            repo.materialise();
            let path = PathBuf::from("a/test_one.py");
            let watcher = ScriptedWatcher {
                judgment: if $changed { WatchJudgment::Changed(path.clone()) } else { WatchJudgment::Kept },
                reports: vec![WatchReport::Written { received: Instant::now(), path }],
                deadlines: Default::default(),
            };
            let (report, result) = prove_watched_tree_with(&repo, &watcher);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            for test in [&child, &parent] {
                assert!(report.ran.iter().any(|run| &run.case.id == test), "{test}: {}", report.text());
            }
            assert_eq!(report.exit, if $changed { 5 } else { 0 }, "{}", report.text());
            assert_eq!(repo.store.observations_of(&[child]).unwrap().is_empty(), $changed, "{}", report.text());
            assert!(!repo.store.observations_of(&[parent]).unwrap().is_empty(), "{}", report.text());
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), $changed, "{}", report.text());
            assert_eq!(repo.store.latest_receipt("repo", "rit").unwrap().is_none(), $changed, "{}", report.text());
        }
    )+};
}

parent_result_cases! {
    watch_settlement_parent_result_quiet: false,
    watch_settlement_parent_result_withdrawn_child: true,
}

struct StopAtDrain;

impl Watcher for StopAtDrain {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { Ok(()) }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { RunWatchReports::Table(Vec::new()) }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> {
        cjin_runner::request_stop();
        Vec::new()
    }
}

impl WatchJudge for StopAtDrain {
    fn judge(&self, _: (SystemTime, Instant), _: &[Row], _: &RunEvidence, _: &[WatchReport]) -> WatchJudgment {
        WatchJudgment::Kept
    }
}

#[test]
fn watch_settlement_stop_bound_keeps_finished_work_after_window() {
    if !stand_ins::told_row_in_child("watch_settlement_stop_bound_keeps_finished_work_after_window", "bound") { return; }
    let mut repo = Repo::new();
    let test = stand_ins::id("a/test_one.py");
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.outcomes.retain(|id, _| id == &test);
    repo.bound_at_run_end = true;
    repo.materialise();
    repo.store.start_call(&CallStart {
        pid: 1, started_ms: 1, folder: repo.top().to_path_buf(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    let watcher = ScriptedWatcher { judgment: WatchJudgment::Kept, reports: vec![], deadlines: Default::default() };
    let mut report = Report::default();
    let (_, result) = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.watch = settings_from_named(
            PlaceRead::Text("[watch]\nmode='files'\nsettle_ms=1000\n".into()), Path::new("jin.toml"),
        ).unwrap().watch;
        let world = World { config: &config, ..*world };
        let ask = Ask {
            include_ignored: false, level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
            commit: "HEAD".into(), plan: false, full: true, because: "asked".into(), jobs: 1,
            default_base: DefaultBase::None,
        };
        cjin_procedure::prove_on_clock(&world, &repo.store, Some(&watcher), &ask, &mut report, &|| Duration::ZERO)
    });
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.ran.len(), 1, "{}", report.text());
    assert_eq!(report.ran[0].case.id, test);
    let cut = cjin_runner::deadline().unwrap();
    let deadlines = watcher.deadlines.lock().unwrap();
    assert_eq!(deadlines.len(), 1);
    assert!(deadlines[0] >= cut + Duration::from_secs(1));
    assert_eq!(deadlines[0], cut.max(report.ran[0].ended_monotonic) + Duration::from_secs(1));
    assert!(!repo.store.observations_of(&[test]).unwrap().is_empty());
    assert!(!repo.store.inventories_of("py:a").unwrap().is_empty());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
}

#[test]
fn watch_settlement_stop_told_at_drain_withdraws_all_staged_work() {
    if !stand_ins::told_row_in_child("watch_settlement_stop_told_at_drain_withdraws_all_staged_work", "told") { return; }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.materialise();
    let (report, result, _) = prove_scripted(&repo, &StopAtDrain, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
    assert!(!repo.listed.lock().unwrap().is_empty());
    assert!(report.told, "{}", report.text());
    assert!(report.text().contains("What finished is not kept."), "{}", report.text());
    for run in &report.ran {
        assert!(repo.store.observations_of(&[run.case.id.clone()]).unwrap().is_empty());
    }
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn watch_settlement_bound_placement_with_spoiled_listing() {
    let name = "watch_settlement_bound_placement_with_spoiled_listing";
    if !stand_ins::told_row_in_child(name, name) { return; }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.file_of_error_after_listing = Some((
        "py:a".into(), stand_ins::id("a/test_one.py"),
        cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Bound,
            cjin_runner::stopped_text("a placement", Duration::ZERO, true, "")),
    ));
    repo.materialise();
    let path = PathBuf::from("a/test_one.py");
    let changed = ScriptedWatcher {
        judgment: WatchJudgment::Changed(path.clone()),
        reports: vec![WatchReport::Written { received: Instant::now(), path }],
        deadlines: Default::default(),
    };
    let (report, _, _) = prove_scripted(&repo, &changed, false);
    assert!(!repo.listed.lock().unwrap().is_empty(), "{}", report.text());
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    assert!(!report.told, "{}", report.text());
}

#[test]
fn watch_settlement_retryable_read_recovers_and_settles() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.reads_window.recovers = Some(true);
    repo.materialise();
    repo.store.start_call(&CallStart {
        pid: 1, started_ms: 1, folder: repo.top().to_path_buf(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    let watcher = ScriptedWatcher { judgment: WatchJudgment::Kept, reports: vec![], deadlines: Default::default() };
    let mut report = Report::default();
    let (_, result) = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.watch = settings_from_named(
            PlaceRead::Text("[watch]\nmode='files'\nsettle_ms=0\n".into()), Path::new("jin.toml"),
        ).unwrap().watch;
        let world = World { config: &config, ..*world };
        let ask = Ask {
            include_ignored: false, level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
            commit: "HEAD".into(), plan: false, full: false, because: "asked".into(), jobs: 1,
            default_base: DefaultBase::None,
        };
        cjin_procedure::prove_on_clock(&world, &repo.store, Some(&watcher), &ask, &mut report, &|| Duration::ZERO)
    });
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(repo.reads_window.totals.lock().unwrap().len(), 1, "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!repo.store.observations_of(&[stand_ins::id("a/test_one.py")]).unwrap().is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "{}", report.text());
    assert_eq!(watcher.deadlines.lock().unwrap().len(), 1);
}

#[test]
fn watch_settlement_plan_writes_no_hold() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.materialise();
    let watcher = ScriptedWatcher { judgment: WatchJudgment::Kept, reports: vec![], deadlines: Default::default() };
    let (report, result, writes) = prove_scripted(&repo, &watcher, true);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!writes.iter().any(|write| write == "hold_answered"), "{writes:?}");
    assert!(watcher.deadlines.lock().unwrap().is_empty());
}

#[test]
fn spec_12_2_refused_queued_receipt_blocks_its_ancestors() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.reads_window.refuse_receipt = Some(("zone:a".into(), "zut".into()));
    repo.materialise();
    let (report, result) = prove_watched_tree(&repo);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 5, "SPEC 12.2: {}", report.text());
    assert!(report.text().contains("no longer holds"), "SPEC 12.2: {}", report.text());
    assert!(report.faults.is_empty(), "{:?}", report.faults);
    let attempts = repo.reads_window.receipt_attempts.lock().unwrap();
    assert_eq!(attempts.iter().filter(|(node, level)| node == "zone:a" && level == "zut").count(), 1);
    assert!(!attempts.iter().any(|(node, level)| (node == "zone:a" && level == "zit") || node == "repo"), "{attempts:?}");
    for (node, level) in [("zone:a", "zut"), ("zone:a", "zit"), ("repo", "rit")] {
        assert!(repo.store.latest_receipt(node, level).unwrap().is_none(), "SPEC 12.2: {node} {level}: {}", report.text());
    }
    assert!(!repo.store.observations_of(&["py:a/test_one.py::test_one".into()]).unwrap().is_empty(),
        "SPEC 12.2: settled result lost: {}", report.text());
}

#[test]
fn spec_12_2_second_receipt_write_failure_keeps_first_and_stops_later_writes() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.reads_window.fail_receipt_attempt = Some(2);
    repo.materialise();
    let (report, result) = prove_watched_tree(&repo);
    assert!(result.is_err(), "SPEC 7.8: {}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{:?}", report.faults);
    let attempts = repo.reads_window.receipt_attempts.lock().unwrap();
    assert_eq!(attempts.len(), 2, "{attempts:?}");
    assert!(repo.store.latest_receipt(&attempts[0].0, &attempts[0].1).unwrap().is_some(), "{attempts:?}");
    assert!(repo.store.latest_receipt(&attempts[1].0, &attempts[1].1).unwrap().is_none(), "{attempts:?}");
    assert!(!attempts.iter().any(|(node, _)| node == "repo"), "{attempts:?}");
}
