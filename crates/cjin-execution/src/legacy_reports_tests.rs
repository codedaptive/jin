// codechi:test zut
use super::legacy_reports;
use crate::Execution;
use cjin_rows::{CannotWatch, RunWatchReports, WatchMode, WatchReport, Watcher};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};
use tracer_fake::Fake;

struct Mismatched(RunWatchReports);

impl Watcher for Mismatched {
    fn mode(&self) -> WatchMode { WatchMode::Legacy }

    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }

    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { self.0.clone() }

    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}

#[test]
fn a_legacy_watcher_answering_in_another_form_counts_as_a_lost_event() {
    let top = Path::new(".");
    let evaluator = cjin_evaluator::Evaluator::new(top).set_up().unwrap();
    let tracer = Fake::new([]);
    for (row, reports) in [("off", RunWatchReports::Off), ("table", RunWatchReports::Table(Vec::new()))] {
        let watcher = Mismatched(reports);
        let ctx = Execution {
            config: &Default::default(), tracked: &BTreeSet::new(), evaluator: &evaluator,
            state: top, tracer: &tracer, tools: None, events: Some(&watcher),
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let changes = legacy_reports(&ctx, SystemTime::UNIX_EPOCH, Instant::now());
        assert!(changes.is_some_and(|changes| changes.lost), "{row}");
    }
}
