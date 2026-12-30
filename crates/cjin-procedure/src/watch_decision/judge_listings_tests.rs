// codechi:test zut
use super::WatchDecision;
use cjin_discovery::StagedListing;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher, WT};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct ListingLoss;

impl Watcher for ListingLoss {
    fn mode(&self) -> WatchMode { WatchMode::Directories }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}

impl WatchJudge for ListingLoss {
    fn judge(&self, _: (SystemTime, Instant), reads: &[Row], _: &RunEvidence, _: &[WatchReport]) -> WatchJudgment {
        match reads[0].name.as_str() {
            "shared/build" => WatchJudgment::Lost,
            "src/changed" => WatchJudgment::Changed("src/changed".into()),
            _ => WatchJudgment::Kept,
        }
    }
}

#[test]
fn listing_judgments_are_independent_of_source_and_run_id() {
    let start = Instant::now();
    let listings = [("a", "shared/build"), ("b", "src/other"), ("c", "src/changed")].map(|(id, file)| StagedListing {
        id: id.into(), source: "py:src".into(), started: (UNIX_EPOCH, start), reads: vec![Row::new(WT, file, "before")],
    });
    let mut decision = WatchDecision { lost_runs: ["b".into()].into(), ..Default::default() };
    decision.judge_listings(&ListingLoss, &listings, &[]);
    assert!(decision.withdraw_listing("a"));
    assert!(!decision.withdraw("a"));
    assert!(!decision.withdraw_listing("b"));
    assert!(decision.withdraw("b"));
    assert_eq!(decision.listings["c"], "src/changed");
    assert!(decision.withdraw_listing("c"));
}
