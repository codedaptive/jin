// codechi:test zit
mod stand_ins;

use cjin_config::{settings_from_named, PlaceRead};
use cjin_procedure::{Ask, DefaultBase, TableWatch, World};
use cjin_report::Report;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, WatchRoots, Watcher};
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

macro_rules! no_watch_roots {
    ($($watcher:ty),+) => {$ (
        impl WatchRoots for $watcher {
            fn watch_roots(&self, _: &[String], _: &dyn Fn() -> bool) -> Vec<PathBuf> { Vec::new() }
            fn listing_links(&self, _: &str, _: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> { Vec::new() }
        }
    )+};
}

no_watch_roots!(ScriptedWatcher, QuietWatcher, EvidenceWatcher, StopAtDrain);

fn table<W: WatchJudge + WatchRoots>(watcher: &W) -> Option<TableWatch<'_>> {
    Some(TableWatch { judge: watcher, roots: watcher })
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
                let watcher = match $mode {
                    WatchMode::Files | WatchMode::Directories => table(&_watcher),
                    WatchMode::Off | WatchMode::Legacy => None,
                };
                cjin_procedure::prove_on_clock(&world, &repo.store, watcher, &ask, &mut report, &|| Duration::ZERO)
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

fn prove_watched_tree_with<W: WatchJudge + WatchRoots>(repo: &Repo, watcher: &W) -> (Report, Result<(), cjin_runner::RunFault>) {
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
            &world, &repo.store, table(watcher), &ask, &mut report, &|| Duration::ZERO,
        )
    });
    (report, result)
}

fn prove_watched_tree(repo: &Repo) -> (Report, Result<(), cjin_runner::RunFault>) {
    prove_watched_tree_with(repo, &QuietWatcher(WatchMode::Files))
}

fn prove_scripted<W: WatchJudge + WatchRoots>(repo: &Repo, watcher: &W, plan: bool) -> (Report, Result<(), cjin_runner::RunFault>, Vec<String>) {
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
        cjin_procedure::prove_on_clock(&world, &repo.store, table(watcher), &ask, &mut report, &|| Duration::ZERO)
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

macro_rules! lost_listing_gone_cases {
    ($($name:ident: ($judgment:expr, $lost:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            repo.ignored = repo.outcomes.keys().cloned().collect();
            repo.materialise();
            let test = stand_ins::id("a/test_one.py");
            let rows = [Row::new(cjin_rows::WT, "a/missing.py", "old")];
            repo.store.save_inventory_needing("py:a", "old", &rows, &[test.clone()], &[], None,
                &[(test.clone(), "a/test_one.py".into())]).unwrap();
            repo.store.save_run(&cjin_store::SavedRun {
                test: &test, key: "old", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass",
                output: "", caller: "test", group: None, reason: None,
            }, &[]).unwrap();
            let watcher = ScriptedWatcher { judgment: $judgment, reports: vec![], deadlines: Default::default() };
            let (report, result, _) = prove_scripted(&repo, &watcher, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert!(repo.listed.lock().unwrap().contains(&"py:a".to_string()), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
            let gone = format!("{test} tests a/missing.py, which no longer exists.");
            assert_eq!(report.text().contains(&gone), $lost, "{}", report.text());
            assert_eq!(report.exit, if $lost { 5 } else { 0 }, "{}", report.text());
        }
    )+};
}

lost_listing_gone_cases! {
    watch_settlement_lost_listing_looks_for_gone_files: (WatchJudgment::Lost, true),
    watch_settlement_kept_listing_does_not_report_gone_files: (WatchJudgment::Kept, false),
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
    ($($name:ident: ($changed:expr, $bounded:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            if $bounded && !stand_ins::told_row_in_child(stringify!($name), stringify!($name)) { return; }
            let mut repo = Repo::new();
            let child = stand_ins::id("a/test_one.py");
            let parent = stand_ins::id("top/test_all.py");
            repo.cargo_roots.clear();
            repo.reads.insert(child.clone(), vec!["a/src.py".into()]);
            repo.reads.insert(parent.clone(), vec!["Makefile".into()]);
            if $bounded { repo.bound_at_case_end = Some(parent.clone()); }
            repo.materialise();
            let path = PathBuf::from("a/test_one.py");
            let watcher = ScriptedWatcher {
                judgment: if $changed { WatchJudgment::Changed(path.clone()) } else { WatchJudgment::Kept },
                reports: vec![WatchReport::Written { received: Instant::now(), path }],
                deadlines: Default::default(),
            };
            let (report, result) = prove_watched_tree_with(&repo, &watcher);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            if $bounded {
                let cut = cjin_runner::deadline().unwrap();
                assert!(cut <= Instant::now());
                let deadlines = watcher.deadlines.lock().unwrap();
                assert_eq!(deadlines.len(), 1);
                assert!(deadlines[0] >= cut);
            }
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
    watch_settlement_parent_result_quiet: (false, false),
    watch_settlement_parent_result_withdrawn_child: (true, false),
    watch_settlement_parent_result_bounded_withdrawn_child: (true, true),
}

struct EvidenceWatcher {
    folder: PathBuf,
    path: PathBuf,
    seen: std::sync::Mutex<Vec<RunEvidence>>,
}

impl Watcher for EvidenceWatcher {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { Ok(()) }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { RunWatchReports::Table(Vec::new()) }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> {
        vec![WatchReport::Named { received: Instant::now(), path: self.path.clone() }]
    }
}

impl WatchJudge for EvidenceWatcher {
    fn judge(&self, _: (SystemTime, Instant), reads: &[Row], evidence: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        if !reads.iter().any(|row| row.kind == cjin_rows::LIST && Path::new(&row.name) == self.folder.as_path())
            || !reports.iter().any(|report| matches!(report, WatchReport::Named { path, .. } if path == &self.path)) {
            return WatchJudgment::Kept;
        }
        self.seen.lock().unwrap().push(evidence.clone());
        if evidence.created.contains(&self.path) || evidence.removed.contains(&self.path)
            || evidence.renamed.contains_key(&self.path) || evidence.renamed.values().any(|path| path == &self.path) {
            WatchJudgment::Kept
        } else {
            WatchJudgment::Changed(self.path.clone())
        }
    }
}

macro_rules! evidence_settlement_cases {
    ($($name:ident: ($listing:expr, $mutation:literal, $kept:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            repo.listing_rows = true;
            let test = stand_ins::id("a/test_one.py");
            let folder = if $listing { "a" } else { "a/run-reads" };
            let path = PathBuf::from(folder).join("changed.py");
            match $mutation {
                "created" => { repo.evidence.created.insert(path.clone()); }
                "removed" => { repo.evidence.removed.insert(path.clone()); }
                "renamed" => { repo.evidence.renamed.insert(path.clone(), PathBuf::from(folder).join("before.py")); }
                _ => {}
            }
            if $listing {
                repo.ignored = repo.outcomes.keys().cloned().collect();
            } else {
                repo.lists.insert(test.clone(), vec![folder.into()]);
            }
            repo.materialise();
            let watcher = EvidenceWatcher { folder: folder.into(), path, seen: Default::default() };
            let (report, result, _) = prove_scripted(&repo, &watcher, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            let seen = watcher.seen.lock().unwrap();
            assert!(!seen.is_empty(), "the watched {} was not judged: {}", folder, report.text());
            assert!(seen.iter().any(|evidence| evidence == &repo.evidence), "{seen:?}");
            if $listing {
                assert!(report.ran.is_empty(), "{}", report.text());
                assert_eq!(!repo.store.inventories_of("py:a").unwrap().is_empty(), $kept, "{}", report.text());
            } else {
                assert!(report.ran.iter().any(|run| run.case.id == test), "{}", report.text());
                assert_eq!(!repo.store.observations_of(&[test]).unwrap().is_empty(), $kept, "{}", report.text());
            }
            assert_eq!(report.exit, if $kept { 0 } else { 5 }, "{}", report.text());
        }
    )+};
}

evidence_settlement_cases! {
    watch_settlement_run_created_excused: (false, "created", true),
    watch_settlement_run_removed_excused: (false, "removed", true),
    watch_settlement_run_renamed_excused: (false, "renamed", true),
    watch_settlement_run_untraced_withdrawn: (false, "untraced", false),
    watch_settlement_listing_created_excused: (true, "created", true),
    watch_settlement_listing_removed_excused: (true, "removed", true),
    watch_settlement_listing_renamed_excused: (true, "renamed", true),
    watch_settlement_listing_untraced_withdrawn: (true, "untraced", false),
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
        cjin_procedure::prove_on_clock(&world, &repo.store, table(&watcher), &ask, &mut report, &|| Duration::ZERO)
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
fn watch_settlement_told_during_placement_does_not_settle_listing() {
    let name = "watch_settlement_told_during_placement_does_not_settle_listing";
    if !stand_ins::told_row_in_child(name, name) { return; }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.file_of_error_after_listing = Some((
        "py:a".into(), stand_ins::id("a/test_one.py"),
        cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Ended, cjin_runner::told_to_stop("a placement")),
    ));
    repo.stop_at_file_of_error = true;
    repo.materialise();
    let watcher = ScriptedWatcher { judgment: WatchJudgment::Kept, reports: vec![], deadlines: Default::default() };
    let (report, _, _) = prove_scripted(&repo, &watcher, false);
    assert!(repo.listed.lock().unwrap().contains(&"py:a".to_string()), "{}", report.text());
    assert!(cjin_runner::stop_requested(), "the placement did not receive the stop signal");
    assert!(report.told, "{}", report.text());
    let text = report.text();
    let told: Vec<_> = text.lines().filter(|line| line.strip_prefix("finding: ").unwrap_or(line)
        .starts_with("Jin was told to stop; it ended ")).collect();
    assert_eq!(told.len(), 1, "{text}");
    assert!(told[0].contains("What finished is not kept."), "{text}");
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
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
        cjin_procedure::prove_on_clock(&world, &repo.store, table(&watcher), &ask, &mut report, &|| Duration::ZERO)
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
