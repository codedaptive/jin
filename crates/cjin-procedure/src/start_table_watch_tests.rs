// codechi:test zut
use super::watch_once;
use crate::TableWatch;
use cjin_cases::cannot_watch_fault;
use cjin_report::Report;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, WatchRoots, Watcher};
use cjin_runner::{RunFault, StopKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};

#[derive(Default)]
struct Fake {
    refuses: bool,
    stops_in_look: bool,
    stop: Mutex<Option<StopKind>>,
    looks: Mutex<Vec<Vec<String>>>,
    starts: Mutex<Vec<Vec<PathBuf>>>,
}

fn refusal() -> CannotWatch {
    CannotWatch { folder: "/repo/a".into(), cause: "denied".into() }
}

impl Watcher for Fake {
    fn mode(&self) -> WatchMode { WatchMode::Directories }
    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        self.starts.lock().unwrap().push(roots.to_vec());
        if self.refuses { Err(refusal()) } else { Ok(()) }
    }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}

impl WatchJudge for Fake {
    fn judge(&self, _: (SystemTime, Instant), _: &[Row], _: &RunEvidence, _: &[WatchReport]) -> WatchJudgment { unreachable!() }
}

impl WatchRoots for Fake {
    fn watch_roots(&self, listing_roots: &[String], go: &dyn Fn() -> bool) -> Vec<PathBuf> {
        self.looks.lock().unwrap().push(listing_roots.to_vec());
        if self.stops_in_look {
            assert!(go());
            *self.stop.lock().unwrap() = Some(StopKind::Bound);
            assert!(!go());
        }
        vec!["/closed".into(), "/repo".into()]
    }
    fn listing_links(&self, _: &str, _: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> { unreachable!() }
}

fn call(
    fake: &Fake, started: &OnceLock<Vec<PathBuf>>, refused: &mut Option<String>, cut: Option<StopKind>, report: &mut Report,
) -> Result<Option<StopKind>, RunFault> {
    let can_list = |root: &Path| root != Path::new("/closed");
    let permit = || cut.or(*fake.stop.lock().unwrap());
    watch_once(TableWatch { judge: fake, roots: fake }, &can_list, started, &["a".to_string()], refused, &permit, report)
}

#[test]
fn the_watch_starts_once_for_the_folders_the_listing_roots_name() {
    let (fake, started, mut refused, mut report) = (Fake::default(), OnceLock::new(), None, Report::default());
    for _ in 0..2 {
        assert!(matches!(call(&fake, &started, &mut refused, None, &mut report), Ok(None)));
    }
    assert_eq!(*fake.looks.lock().unwrap(), [vec!["a".to_string()]]);
    assert_eq!(*fake.starts.lock().unwrap(), [vec![PathBuf::from("/repo")]]);
    assert_eq!(started.get(), Some(&vec![PathBuf::from("/repo")]));
}

#[test]
fn a_root_that_cannot_be_listed_is_left_out_of_the_watch() {
    let (fake, started, mut refused, mut report) = (Fake::default(), OnceLock::new(), None, Report::default());
    assert!(matches!(call(&fake, &started, &mut refused, None, &mut report), Ok(None)));
    assert!(!fake.starts.lock().unwrap().iter().flatten().any(|root| root == Path::new("/closed")));
    assert_eq!(started.get(), Some(&vec![PathBuf::from("/repo")]));
    assert_eq!(report.exit, 0);
}

#[test]
fn a_refused_start_is_the_answer_to_every_later_attempt_and_is_not_retried() {
    let (fake, started, mut refused) = (Fake { refuses: true, ..Default::default() }, OnceLock::new(), None);
    for _ in 0..2 {
        let mut report = Report::default();
        let ended = call(&fake, &started, &mut refused, None, &mut report);
        assert!(matches!(ended, Err(RunFault::Failed(error)) if error == cannot_watch_fault(&refusal())));
        assert_eq!(report.exit, 4);
        assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["cannot-watch"]);
    }
    assert_eq!(fake.starts.lock().unwrap().len(), 1);
    assert_eq!(started.get(), None);
}

#[test]
fn a_cut_call_starts_no_watch() {
    for (cut, stops_in_look) in [(Some(StopKind::Bound), false), (None, true)] {
        let fake = Fake { stops_in_look, ..Default::default() };
        let (started, mut refused, mut report) = (OnceLock::new(), None, Report::default());
        let ended = call(&fake, &started, &mut refused, cut, &mut report);
        assert!(matches!(ended, Ok(Some(StopKind::Bound))), "stops in look: {stops_in_look}");
        assert!(fake.starts.lock().unwrap().is_empty(), "stops in look: {stops_in_look}");
        assert_eq!(started.get(), None, "stops in look: {stops_in_look}");
    }
}
