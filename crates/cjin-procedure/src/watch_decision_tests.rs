// codechi:test zut
use super::WatchDecision;
use cjin_discovery::StagedListing;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher, LIST, WT};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct ListingJudge(Instant);

impl Watcher for ListingJudge {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}

impl WatchJudge for ListingJudge {
    fn judge(&self, start: (SystemTime, Instant), reads: &[Row], _: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        assert_eq!(start, (UNIX_EPOCH, self.0));
        assert_eq!(reports.len(), 1);
        assert_eq!(reads, [
            Row::new(LIST, "a", "before"), Row::new(WT, "a/test.py", "trace"),
            Row::new(WT, "shared/build", "build"), Row::new(LIST, "a/sub", "walk"),
        ]);
        WatchJudgment::Changed("a/sub".into())
    }
}

#[test]
fn listing_uses_attempt_start_and_adds_only_missing_folders_under_the_root() {
    let start = Instant::now();
    let mut listings = [StagedListing {
        id: "same".into(), source: "py:a".into(), started: (UNIX_EPOCH, start),
        reads: vec![Row::new(LIST, "a", "before"), Row::new(WT, "a/test.py", "trace"), Row::new(WT, "shared/build", "build")],
    }];
    let mut decision = WatchDecision::default();
    let reports = [WatchReport::Written { received: start, path: "a/sub".into() }];
    decision.judge_listings(&ListingJudge(start), &mut listings, &reports, |root| {
        assert_eq!(root, "a");
        vec![Row::new(LIST, "a", "after"), Row::new(LIST, "a/sub", "walk"), Row::new(LIST, "also", "other")]
    });
    assert_eq!(decision.listings["same"], "a/sub");
    assert!(decision.withdraw_listing("same"));
    assert!(!decision.withdraw("same"));
}
