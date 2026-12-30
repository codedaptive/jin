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
