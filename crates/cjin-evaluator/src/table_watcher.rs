use cjin_rows::{
    CannotWatch, GitView, RunWatchReports, WatchClock, WatchEvent, WatchEventSource, WatchMode,
    WatchReport, WatchSignal, Watcher,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

#[path = "table_folder_changed.rs"]
mod table_folder_changed;
#[path = "table_watcher_judge.rs"]
mod table_watcher_judge;
#[path = "table_watcher_judging.rs"]
mod table_watcher_judging;
#[path = "table_watcher_new.rs"]
mod table_watcher_new;
#[cfg(test)]
#[path = "table_watcher_tests.rs"]
mod table_watcher_tests;
#[cfg(test)]
#[path = "table_watcher_judge_tests.rs"]
mod table_watcher_judge_tests;

pub struct TableWatcher<'a> {
    mode: WatchMode,
    source: &'a dyn WatchEventSource,
    clock: &'a dyn WatchClock,
    inputs: Option<JudgeInputs<'a>>,
}

struct JudgeInputs<'a> {
    top: PathBuf,
    git: &'a dyn GitView,
    tracked: &'a BTreeSet<String>,
    aliases: crate::WatchAliases,
}

fn in_walk(inputs: &JudgeInputs<'_>, path: &Path) -> bool {
    path == inputs.top || !path.starts_with(&inputs.top)
        || super::relevant(&inputs.top, path, Some(inputs.tracked), false).is_some()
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
        WatchSignal::Refused { folder, cause } => WatchReport::CannotWatch { received, folder, cause },
        WatchSignal::Lost { since, folder } => WatchReport::Lost { since, received, folder },
    }
}
