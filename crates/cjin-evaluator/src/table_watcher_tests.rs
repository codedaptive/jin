use super::TableWatcher;
use cjin_rows::{
    CannotWatch, RunWatchReports, WatchClock, WatchEvent, WatchEventSource, WatchMode, WatchReport, WatchSignal,
    Watcher,
};
use std::collections::{BTreeSet, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

struct Clock(Mutex<Instant>);

impl WatchClock for Clock {
    fn now(&self) -> Instant { *self.0.lock().unwrap() }
}

struct Source<'a> {
    clock: &'a Clock,
    events: Mutex<VecDeque<WatchEvent>>,
    deadlines: Mutex<Vec<Instant>>,
    takes: Mutex<Vec<Instant>>,
    arrives_at_timeout: Mutex<Vec<WatchEvent>>,
    starts:Mutex<Vec<(WatchMode, Vec<PathBuf>)>>,
    refusal: Option<CannotWatch>,
}

impl WatchEventSource for Source<'_> {
    fn start(&self, mode: WatchMode, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        self.starts.lock().unwrap().push((mode, roots.to_vec()));
        self.refusal.clone().map_or(Ok(()), Err)
    }

    fn try_next(&self, deadline: Instant) -> Option<WatchEvent> {
        self.takes.lock().unwrap().push(deadline);
        let cutoff = deadline.min(self.clock.now());
        let mut events = self.events.lock().unwrap();
        if events.front().is_some_and(|event| event.received <= cutoff) {
            events.pop_front()
        } else {
            None
        }
    }

    fn next_until(&self, deadline: Instant) -> Option<WatchEvent> {
        self.deadlines.lock().unwrap().push(deadline);
        let mut events = self.events.lock().unwrap();
        let mut now = self.clock.0.lock().unwrap();
        if events.front().is_some_and(|event| event.received <= deadline) {
            let event = events.pop_front().unwrap();
            *now = (*now).max(event.received);
            Some(event)
        } else {
            *now = (*now).max(deadline);
            events.extend(self.arrives_at_timeout.lock().unwrap().drain(..));
            None
        }
    }
}

fn source(clock: &Clock, events: Vec<WatchEvent>) -> Source<'_> {
    Source {
        clock,
        events: Mutex::new(events.into()),
        deadlines: Mutex::new(Vec::new()),
        takes: Mutex::new(Vec::new()),
        arrives_at_timeout: Mutex::new(Vec::new()),
        starts:Mutex::new(Vec::new()),
        refusal: None,
    }
}

fn at(base: Instant, ms: u64) -> Instant { base + Duration::from_millis(ms) }

#[test]
fn drain_until_takes_one_window_for_all_runs() {
    let base = Instant::now();
    let clock = Clock(Mutex::new(at(base, 10)));
    let first = PathBuf::from("/repo/first.rs");
    let second = PathBuf::from("/repo/second.rs");
    let outside = PathBuf::from("/repo/after.rs");
    let events = source(&clock, vec![
        WatchEvent { received: at(base, 5), signal: WatchSignal::Written(first.clone()) },
        WatchEvent { received: at(base, 18), signal: WatchSignal::Named(second.clone()) },
        WatchEvent { received: at(base, 21), signal: WatchSignal::Written(outside) },
    ]);
    let watcher = TableWatcher::new(WatchMode::Files, &events, &clock);
    watcher.start(&[PathBuf::from("/repo")]).unwrap();
    for run in [at(base, 1), at(base, 8)] {
        assert_eq!(watcher.reports_for_run(SystemTime::UNIX_EPOCH, run), RunWatchReports::Table(Vec::new()));
    }
    assert_eq!(events.events.lock().unwrap().len(), 3);
    assert!(events.deadlines.lock().unwrap().is_empty());
    assert_eq!(watcher.drain_until(at(base, 20)), vec![
        WatchReport::Written { received: at(base, 5), path: first },
        WatchReport::Named { received: at(base, 18), path: second },
    ]);
    assert_eq!(events.events.lock().unwrap().len(), 1);
    assert_eq!(clock.now(), at(base, 20));
    assert!(events.deadlines.lock().unwrap().iter().all(|deadline| *deadline == at(base, 20)));
    assert_eq!(*events.takes.lock().unwrap(), vec![at(base, 20)]);
}

#[test]
fn drain_until_zero_takes_only_queued_events() {
    let base = Instant::now();
    let clock = Clock(Mutex::new(at(base, 1)));
    let path = PathBuf::from("/repo/queued");
    let events = source(&clock, vec![
        WatchEvent { received: base, signal: WatchSignal::Written(path.clone()) },
        WatchEvent { received: at(base, 1), signal: WatchSignal::Named(PathBuf::from("/repo/later")) },
    ]);
    let watcher = TableWatcher::new(WatchMode::Files, &events, &clock);
    assert_eq!(watcher.drain_until(base), vec![WatchReport::Written { received: base, path }]);
    assert_eq!(events.events.lock().unwrap().len(), 1);
    assert!(events.deadlines.lock().unwrap().is_empty());
    assert_eq!(*events.takes.lock().unwrap(), vec![base, base]);
}

#[test]
fn drain_until_takes_an_event_queued_as_the_wait_times_out() {
    let base = Instant::now();
    let clock = Clock(Mutex::new(base));
    let path = PathBuf::from("/repo/last");
    let events = source(&clock, vec![]);
    events.arrives_at_timeout.lock().unwrap().push(
        WatchEvent { received: at(base, 10), signal: WatchSignal::Written(path.clone()) },
    );
    let watcher = TableWatcher::new(WatchMode::Files, &events, &clock);
    assert_eq!(watcher.drain_until(at(base, 10)), vec![WatchReport::Written { received: at(base, 10), path }]);
    assert_eq!(*events.deadlines.lock().unwrap(), vec![at(base, 10)]);
    assert_eq!(*events.takes.lock().unwrap(), vec![at(base, 10), at(base, 10)]);
}

#[test]
fn drain_until_does_not_extend_the_deadline_for_traffic() {
    let base = Instant::now();
    let clock = Clock(Mutex::new(base));
    let events = source(&clock, (1..=30).map(|ms| WatchEvent {
        received: at(base, ms), signal: WatchSignal::Written(PathBuf::from(format!("/repo/{ms}"))),
    }).collect());
    let watcher = TableWatcher::new(WatchMode::Files, &events, &clock);
    let reports = watcher.drain_until(at(base, 10));
    assert_eq!(reports.len(), 10);
    assert_eq!(reports.last(), Some(&WatchReport::Written { received: at(base, 10), path: PathBuf::from("/repo/10") }));
    assert_eq!(events.events.lock().unwrap().len(), 20);
    assert_eq!(clock.now(), at(base, 10));
    assert!(events.deadlines.lock().unwrap().iter().all(|deadline| *deadline == at(base, 10)));
}

#[test]
fn drain_until_preserves_folder_snapshots_and_loss_times() {
    let base = Instant::now();
    let clock = Clock(Mutex::new(at(base, 10)));
    let folder = PathBuf::from("/repo/src");
    let names = BTreeSet::from(["a.rs".to_string(), "new.rs".to_string()]);
    let events = source(&clock, vec![
        WatchEvent { received: at(base, 3), signal: WatchSignal::Folder { folder: folder.clone(), names: Ok(names.clone()) } },
        WatchEvent { received: at(base, 4), signal: WatchSignal::Folder { folder: folder.clone(), names: Err("permission denied".into()) } },
        WatchEvent { received: at(base, 8), signal: WatchSignal::Lost { since: base, folder: Some(folder.clone()) } },
        WatchEvent { received: at(base, 9), signal: WatchSignal::Lost { since: at(base, 2), folder: None } },
    ]);
    let watcher = TableWatcher::new(WatchMode::Directories, &events, &clock);
    assert_eq!(watcher.drain_until(at(base, 10)), vec![
        WatchReport::Folder { received: at(base, 3), folder: folder.clone(), names: Ok(names) },
        WatchReport::Folder { received: at(base, 4), folder, names: Err("permission denied".into()) },
        WatchReport::Lost { since: base, received: at(base, 8), folder: Some("/repo/src".into()) },
        WatchReport::Lost { since: at(base, 2), received: at(base, 9), folder: None },
    ]);
}

#[test]
fn drain_until_keeps_the_refused_folder_and_receipt_time() {
    let received = Instant::now();
    let clock = Clock(Mutex::new(received));
    let events = source(&clock, vec![WatchEvent {
        received, signal: WatchSignal::Refused { folder: "/repo/new".into(), cause: "Too many open files (os error 24)".into() },
    }]);
    let watcher = TableWatcher::new(WatchMode::Directories, &events, &clock);
    assert_eq!(watcher.drain_until(at(received, 5)), vec![
        WatchReport::CannotWatch { received, folder: "/repo/new".into(), cause: "Too many open files (os error 24)".into() },
    ]);
}

#[test]
fn start_propagates_the_requested_mode_roots_and_refusal() {
    let clock = Clock(Mutex::new(Instant::now()));
    let folder = PathBuf::from("/repo/outside");
    let error = CannotWatch { folder: folder.clone(), cause: "watch limit reached".into() };
    let mut events = source(&clock, vec![]);
    events.refusal = Some(error.clone());
    let watcher = TableWatcher::new(WatchMode::Directories, &events, &clock);
    assert_eq!(watcher.mode(), WatchMode::Directories);
    assert_eq!(watcher.start(std::slice::from_ref(&folder)), Err(error));
    assert_eq!(*events.starts.lock().unwrap(), vec![(WatchMode::Directories, vec![folder])]);
}
