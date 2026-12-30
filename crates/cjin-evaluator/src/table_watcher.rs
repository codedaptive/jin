use cjin_rows::{
    CannotWatch, RunWatchReports, WatchClock, WatchEvent, WatchEventSource, WatchMode, WatchReport, WatchSignal,
    Watcher,
};
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

#[path = "table_watcher_new.rs"]
mod table_watcher_new;
#[cfg(test)]
#[path = "table_watcher_tests.rs"]
mod table_watcher_tests;

pub struct TableWatcher<'a> {
    mode: WatchMode,
    source: &'a dyn WatchEventSource,
    clock: &'a dyn WatchClock,
}

impl Watcher for TableWatcher<'_> {
    fn mode(&self) -> WatchMode {
        self.mode
    }

    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        self.source.start(self.mode, roots)
    }

    fn reports_for_run(&self, _started: SystemTime, _started_monotonic: Instant) -> RunWatchReports {
        RunWatchReports::Table(Vec::new())
    }

    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> {
        std::iter::from_fn(|| {
            let waited = (self.clock.now() < deadline).then(|| self.source.next_until(deadline)).flatten();
            waited.or_else(|| self.source.try_next(deadline))
        })
        .take_while(|event| event.received <= deadline)
        .map(report)
        .collect()
    }
}

fn report(WatchEvent { received, signal }: WatchEvent) -> WatchReport {
    match signal {
        WatchSignal::Written(path) => WatchReport::Written { received, path },
        WatchSignal::Named(path) => WatchReport::Named { received, path },
        WatchSignal::Folder { folder, names } => WatchReport::Folder { received, folder, names },
        WatchSignal::Lost { since } => WatchReport::Lost { since, received },
    }
}
