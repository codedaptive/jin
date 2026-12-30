// codechi:test zut
use super::WatchDecision;
use cjin_discovery::StagedListing;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher, WT};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct ListingLoss;

struct EvidenceJudge {
    expected: RunEvidence,
    changed: bool,
}

impl Watcher for EvidenceJudge {
    fn mode(&self) -> WatchMode { WatchMode::Directories }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, _: Instant) -> Vec<WatchReport> { unreachable!() }
}

impl WatchJudge for EvidenceJudge {
    fn judge(&self, _: (SystemTime, Instant), _: &[Row], evidence: &RunEvidence, _: &[WatchReport]) -> WatchJudgment {
        assert_eq!(evidence, &self.expected);
        if self.changed { WatchJudgment::Changed("a/changed".into()) } else { WatchJudgment::Kept }
    }
}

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
        evidence: RunEvidence::default(), unwatched_link: None,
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

fn listing_evidence_row(evidence: RunEvidence, changed: bool) {
    let listing = StagedListing {
        id: "listing".into(), source: "py:a".into(), started: (UNIX_EPOCH, Instant::now()),
        reads: vec![], evidence: evidence.clone(), unwatched_link: None,
    };
    let mut decision = WatchDecision::default();
    decision.judge_listings(&EvidenceJudge { expected: evidence, changed }, &[listing], &[]);
    assert_eq!(decision.withdraw_listing("listing"), changed);
    if changed {
        assert_eq!(decision.listings["listing"], "a/changed");
    }
}

macro_rules! evidence_row {
    ($name:ident, $evidence:expr, $changed:expr) => {
        #[test]
        fn $name() { listing_evidence_row($evidence, $changed); }
    };
}

evidence_row!(forwards_created_evidence_and_kept_verdict, RunEvidence { created: ["a/new".into()].into(), ..Default::default() }, false);
evidence_row!(forwards_removed_evidence_and_kept_verdict, RunEvidence { removed: ["a/gone".into()].into(), ..Default::default() }, false);
evidence_row!(forwards_renamed_evidence_and_kept_verdict, RunEvidence { renamed: [("a/to".into(), "a/from".into())].into(), ..Default::default() }, false);
evidence_row!(forwards_unresolved_evidence_and_changed_verdict, RunEvidence { unresolved: ["a/unknown".into()].into(), ..Default::default() }, true);
evidence_row!(forwards_empty_evidence_and_changed_verdict, RunEvidence::default(), true);

#[test]
fn a_link_to_an_unwatched_folder_withdraws_the_listing_by_its_name_without_asking_the_judge() {
    let listing = StagedListing {
        id: "listing".into(), source: "py:a".into(), started: (UNIX_EPOCH, Instant::now()),
        reads: vec![], evidence: RunEvidence::default(), unwatched_link: Some("a/link".into()),
    };
    let mut decision = WatchDecision::default();
    decision.judge_listings(&ListingLoss, &[listing], &[]);
    assert_eq!(decision.listings["listing"], "a/link");
    assert!(decision.withdraw_listing("listing"));
}
