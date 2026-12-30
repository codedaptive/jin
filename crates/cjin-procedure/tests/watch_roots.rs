// codechi:test zit
mod stand_ins;

use cjin_cases::{RunnerConfig, TestCase};
use cjin_config::{settings_from_named, PlaceRead};
use cjin_procedure::{Ask, DefaultBase, Runners, TableWatch, World};
use cjin_report::Report;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, WatchRoots, Watcher};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::{CallKind, CallStart, History, Inventories, Receipts};
use stand_ins::Repo;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

struct WatchFixture {
    mode: WatchMode,
    roots: Vec<PathBuf>,
    starts: Mutex<Vec<Vec<PathBuf>>>,
    events: Mutex<Vec<&'static str>>,
    listings: Mutex<Vec<Vec<String>>>,
    link_lookups: Mutex<Vec<String>>,
    links: Vec<(PathBuf, PathBuf)>,
}

impl WatchFixture {
    fn new(mode: WatchMode, roots: Vec<PathBuf>) -> Self {
        WatchFixture {
            mode, roots, starts: Mutex::default(), events: Mutex::default(), listings: Mutex::default(),
            link_lookups: Mutex::default(), links: vec![],
        }
    }
}

impl Watcher for WatchFixture {
    fn mode(&self) -> WatchMode { self.mode }
    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        self.events.lock().unwrap().push("start");
        self.starts.lock().unwrap().push(roots.to_vec());
        Ok(())
    }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { RunWatchReports::Table(vec![]) }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { vec![] }
}

impl WatchJudge for WatchFixture {
    fn judge(&self, _: (SystemTime, Instant), _: &[Row], _: &RunEvidence, _: &[WatchReport]) -> WatchJudgment {
        WatchJudgment::Kept
    }
}

impl WatchRoots for WatchFixture {
    fn watch_roots(&self, listing_roots: &[String], _: &dyn Fn() -> bool) -> Vec<PathBuf> {
        self.listings.lock().unwrap().push(listing_roots.to_vec());
        self.roots.clone()
    }
    fn listing_links(&self, root: &str, _: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> {
        self.link_lookups.lock().unwrap().push(root.to_owned());
        if root == "a" { self.links.clone() } else { vec![] }
    }
}

struct LoggedRunners<'a> {
    inner: &'a dyn Runners,
    events: &'a Mutex<Vec<&'static str>>,
}

impl Runners for LoggedRunners<'_> {
    fn runner(&self, _: &str) -> &dyn Runner { self }
    fn prebuild(&self, roots: &[String]) { self.inner.prebuild(roots); }
    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<std::collections::BTreeSet<String>, RunError> {
        self.inner.prepare(cases, jobs)
    }
    fn finish(&self) { self.inner.finish(); }
    fn notes(&self) -> Vec<String> { self.inner.notes() }
}

impl Runner for LoggedRunners<'_> {
    fn tool_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.runner(&runner.kind).tool_versions(runner, root)
    }
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.events.lock().unwrap().push("list");
        self.inner.runner(&runner.kind).list(runner, root)
    }
    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> {
        self.events.lock().unwrap().push("placement");
        self.inner.runner("pytest").ting_not_ready()
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.events.lock().unwrap().push("run");
        self.inner.runner("pytest").run_file(cases)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.runner("pytest").stored_file_of(case)
    }
    fn file_of(&self, case: &TestCase) -> Result<String, cjin_runner::RunFault> {
        self.inner.runner("pytest").file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain { self.inner.runner("pytest").chain(case) }
}

fn exercise(repo: &Repo, fixture: &WatchFixture, settings: &str) -> (Report, Result<(), cjin_runner::RunFault>) {
    repo.store.start_call(&CallStart {
        pid: 1, started_ms: 1, folder: repo.top().to_path_buf(), commit: None, kind: CallKind::Prove,
    }).unwrap();
    let mut report = Report::default();
    let (_, result) = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.watch = settings_from_named(PlaceRead::Text(settings.into()), Path::new("jin.toml")).unwrap().watch;
        let runners = LoggedRunners { inner: world.runners, events: &fixture.events };
        let world = World { config: &config, runners: &runners, ..*world };
        let ask = Ask {
            level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
            full: true, because: "asked".into(), jobs: 1, default_base: DefaultBase::None, ..Ask::default()
        };
        cjin_procedure::prove_on_clock(
            &world, &repo.store, Some(TableWatch { judge: fixture, roots: fixture }), &ask, &mut report, &|| Duration::ZERO,
        )
    });
    (report, result)
}

macro_rules! watched_modes {
    ($($name:ident: ($mode:expr, $settings:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.materialise();
            let outside_dir = tempfile::tempdir().unwrap();
            let followed_dir = tempfile::tempdir().unwrap();
            let outside = outside_dir.path().to_path_buf();
            let followed = followed_dir.path().to_path_buf();
            let fixture = WatchFixture::new($mode, vec![repo.top().to_path_buf(), outside.clone(), followed.clone()]);
            let (report, result) = exercise(&repo, &fixture, $settings);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            let starts = fixture.starts.lock().unwrap();
            assert_eq!(starts.len(), 1);
            for root in [repo.top(), outside.as_path(), followed.as_path()] {
                assert!(starts[0].iter().any(|actual| actual == root), "missing {root:?}: {starts:?}");
            }
            let events = fixture.events.lock().unwrap();
            let start = events.iter().position(|event| *event == "start").unwrap();
            let list = events.iter().position(|event| *event == "list").unwrap();
            assert!(start < list, "{events:?}");
            assert!(fixture.listings.lock().unwrap().iter().flatten().any(|root| root == "a"), "listing root absent");
        }
    )+};
}

watched_modes! {
    files_start_before_listing_with_all_roots: (WatchMode::Files, "[watch]\nmode='files'\nsettle_ms=0\n"),
    directories_start_before_listing_with_all_roots: (WatchMode::Directories, "[watch]\nmode='directories'\nsettle_ms=0\n"),
}

macro_rules! unwatched_modes {
    ($($name:ident: ($mode:expr, $settings:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.materialise();
            let fixture = WatchFixture::new($mode, vec![repo.top().to_path_buf()]);
            let (report, result) = exercise(&repo, &fixture, $settings);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            assert!(fixture.starts.lock().unwrap().is_empty());
            assert!(fixture.listings.lock().unwrap().is_empty());
            assert!(fixture.link_lookups.lock().unwrap().is_empty());
            assert!(!repo.listed.lock().unwrap().is_empty());
        }
    )+};
}

unwatched_modes! {
    off_never_starts_or_looks: (WatchMode::Off, "[watch]\nmode='off'\n"),
    legacy_never_starts_or_looks: (WatchMode::Legacy, "watch=true\n"),
}

#[test]
fn start_once_across_a_placement_restart() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.untraced_once.push("py:a".into());
    repo.placement_error = Some(cjin_ting::TingError::TooOld("0.9".into()));
    repo.materialise();
    let fixture = WatchFixture::new(WatchMode::Files, vec![repo.top().to_path_buf()]);
    let (report, result) = exercise(&repo, &fixture, "[watch]\nmode='files'\nsettle_ms=0\n");
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert!(report.slower_paths.iter().any(|path| path.reason == cjin_report::SlowerReason::TingNotReady), "{}", report.text());
    assert_eq!(fixture.starts.lock().unwrap().len(), 1);
    let events = fixture.events.lock().unwrap();
    let at = |from: usize, name: &str| {
        from + events[from..].iter().position(|event| *event == name).unwrap_or_else(|| panic!("no {name}: {events:?}"))
    };
    let placement = at(at(at(0, "start"), "list"), "placement");
    let retry = at(placement, "list");
    at(retry, "run");
    assert!(!events[..retry].contains(&"run"), "{events:?}");
}

#[cfg(unix)]
#[test]
fn roots_that_cannot_be_listed_are_skipped_and_the_listing_succeeds() {
    use std::os::unix::fs::PermissionsExt;
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.materialise();
    let other = tempfile::tempdir().unwrap();
    let closed = other.path().join("closed");
    let missing = other.path().join("missing");
    let file = other.path().join("file");
    std::fs::create_dir(&closed).unwrap();
    std::fs::write(&file, "x").unwrap();
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&closed).is_ok() {
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
        let skip = "SKIP roots_that_cannot_be_listed_are_skipped_and_the_listing_succeeds: a mode-000 folder is still listable";
        std::io::Write::write_all(&mut std::io::stderr(), format!("{skip}\n").as_bytes()).unwrap();
        return;
    }
    let fixture = WatchFixture::new(WatchMode::Directories, vec![closed.clone(), missing, file, repo.top().to_path_buf()]);
    let (report, result) = exercise(&repo, &fixture, "[watch]\nmode='directories'\nsettle_ms=0\n");
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(*fixture.starts.lock().unwrap(), [vec![repo.top().to_path_buf()]]);
    assert!(!repo.listed.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn a_supplied_link_to_a_folder_reaches_the_watcher() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.materialise();
    let target = tempfile::tempdir().unwrap();
    let holder = tempfile::tempdir().unwrap();
    let link = holder.path().join("linked");
    std::os::unix::fs::symlink(target.path(), &link).unwrap();
    let fixture = WatchFixture::new(WatchMode::Directories, vec![repo.top().to_path_buf(), link.clone()]);
    let (report, result) = exercise(&repo, &fixture, "[watch]\nmode='directories'\nsettle_ms=0\n");
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(*fixture.starts.lock().unwrap(), [vec![repo.top().to_path_buf(), link]]);
    assert!(fixture.listings.lock().unwrap().iter().flatten().any(|root| root == "a"), "listing root absent");
}

fn late_link_case(mode: WatchMode, settings: &str) -> (Repo, WatchFixture, Report) {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.ignored = repo.outcomes.keys().cloned().collect();
    let link = repo.top().join("a/late");
    repo.evidence = RunEvidence { created: [link.clone()].into(), ..Default::default() };
    repo.materialise();
    let outside = tempfile::tempdir().unwrap();
    let mut fixture = WatchFixture::new(mode, vec![repo.top().to_path_buf()]);
    fixture.links = vec![(link, outside.path().to_path_buf())];
    let (report, result) = exercise(&repo, &fixture, settings);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    (repo, fixture, report)
}

macro_rules! late_link_withdrawals {
    ($($name:ident: ($mode:expr, $settings:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let (repo, fixture, report) = late_link_case($mode, $settings);
            assert!(!fixture.link_lookups.lock().unwrap().is_empty());
            assert!(!repo.listed.lock().unwrap().is_empty());
            assert!(report.ran.is_empty(), "{}", report.text());
            assert_eq!(report.exit, 5, "{}", report.text());
            assert!(report.faults.is_empty(), "{:?}", report.faults);
            assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
            let line = report.unkept_line.as_deref().unwrap();
            assert!(line.starts_with("py:a: a/late "), "{line}");
        }
    )+};
}

late_link_withdrawals! {
    files_withdraws_a_listing_that_reached_its_own_late_link: (WatchMode::Files, "[watch]\nmode='files'\nsettle_ms=0\n"),
    directories_withdraws_a_listing_that_reached_its_own_late_link:
        (WatchMode::Directories, "[watch]\nmode='directories'\nsettle_ms=0\n"),
}

#[test]
fn off_keeps_the_listing_with_a_late_link_and_does_not_look() {
    let (repo, fixture, report) = late_link_case(WatchMode::Off, "[watch]\nmode='off'\n");
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.unkept_line.is_none(), "{}", report.text());
    assert!(!repo.store.inventories_of("py:a").unwrap().is_empty());
    assert!(fixture.starts.lock().unwrap().is_empty());
    assert!(fixture.link_lookups.lock().unwrap().is_empty());
}
