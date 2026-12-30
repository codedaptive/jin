use cjin_evaluator::watch::{DirectoriesWatchSource, FilesWatchSource, SystemWatchClock, TableWatcher};
use cjin_evaluator::{RepositoryGitView, WatchAliases};
use cjin_procedure::TableWatch;
use cjin_repo_git::Git;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchEventSource, WatchJudge, WatchJudgment, WatchMode, WatchReport, WatchRoots, Watcher};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

pub(super) fn with_table_watch<T>(
    mode: WatchMode, (top, tracked, private): (&Path, &BTreeSet<String>, &Path), (roots, aliases): (&dyn WatchRoots, WatchAliases),
    run: impl FnOnce(Option<TableWatch<'_>>) -> T,
) -> T {
    let judge = table_source(mode, tracked).map(|source| Judge { mode, source, top, tracked, private, aliases });
    run(judge.as_ref().map(|judge| TableWatch { judge, roots }))
}

fn table_source(mode: WatchMode, tracked: &BTreeSet<String>) -> Option<Box<dyn WatchEventSource>> {
    match mode {
        WatchMode::Files => Some(Box::new(FilesWatchSource::new(tracked))),
        WatchMode::Directories => Some(Box::new(DirectoriesWatchSource::new(tracked))),
        WatchMode::Off | WatchMode::Legacy => None,
    }
}

struct Judge<'a> {
    mode: WatchMode,
    source: Box<dyn WatchEventSource>,
    top: &'a Path,
    tracked: &'a BTreeSet<String>,
    private: &'a Path,
    aliases: WatchAliases,
}

impl Judge<'_> {
    fn base(&self) -> TableWatcher<'_> {
        TableWatcher::new(self.mode, self.source.as_ref(), &SystemWatchClock)
    }
}

impl Watcher for Judge<'_> {
    fn mode(&self) -> WatchMode { self.mode }

    fn start(&self, roots: &[PathBuf]) -> Result<(), CannotWatch> { self.base().start(roots) }

    fn reports_for_run(&self, started: SystemTime, started_monotonic: Instant) -> RunWatchReports {
        self.base().reports_for_run(started, started_monotonic)
    }

    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> { self.base().drain_until(deadline) }
}

impl WatchJudge for Judge<'_> {
    fn judge(&self, start: (SystemTime, Instant), reads: &[Row], evidence: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        let view = RepositoryGitView::new(self.top, &Git, Some(self.private));
        self.base().judging(self.top, &view, self.tracked, Some(self.aliases.clone())).judge(start, reads, evidence, reports)
    }
}

#[cfg(test)]
#[path = "with_table_watch_tests.rs"]
mod tests;
