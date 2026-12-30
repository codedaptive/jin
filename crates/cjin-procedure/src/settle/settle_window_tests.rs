// codechi:test zut
use super::settle_tests::{run, Withdrawals};
use super::{MissingStore, Report, StagedListing, WatchWork};
use crate::queued_receipt::QueuedReceipt;
use cjin_rows::{CannotWatch, Row, RunEvidence, RunWatchReports, WatchJudge, WatchJudgment, WatchMode, WatchReport, Watcher, WT};
use cjin_store::Receipt;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Mixed;

impl Watcher for Mixed {
    fn mode(&self) -> WatchMode { WatchMode::Files }
    fn start(&self, _: &[PathBuf]) -> Result<(), CannotWatch> { unreachable!() }
    fn reports_for_run(&self, _: SystemTime, _: Instant) -> RunWatchReports { unreachable!() }
    fn drain_until(&self, deadline: Instant) -> Vec<WatchReport> {
        vec![
            WatchReport::Lost { since: deadline - Duration::from_millis(1), received: deadline, folder: Some("a".into()) },
            WatchReport::Written { received: deadline, path: "c/src".into() },
        ]
    }
}

impl WatchJudge for Mixed {
    fn judge(&self, _: (SystemTime, Instant), reads: &[Row], _: &RunEvidence, reports: &[WatchReport]) -> WatchJudgment {
        assert_eq!(reports.len(), 2);
        if reads.iter().any(|row| row.name == "a/src") {
            WatchJudgment::Lost
        } else if reads.iter().any(|row| row.name == "c/src") {
            WatchJudgment::Changed("c/src".into())
        } else {
            WatchJudgment::Kept
        }
    }
}

#[test]
fn mixed_judgments_withdraw_each_group_once_and_release_independent_work() {
    let start = Instant::now();
    let store = store_memory::Memory::default();
    let withdrawals = Withdrawals::default();
    let missing = MissingStore::new(&store).with_settlement(&withdrawals);
    let mut report = Report {
        ran: vec![run(start, "one", "r1"), run(start, "two", "r2"), run(start, "three", "r1"), run(start, "four", "r3")],
        ..Default::default()
    };
    report.ran[1].reads.push(Row::new(WT, "b/src", "before"));
    report.ran[2].reads.push(Row::new(WT, "a/src", "before"));
    report.ran[3].reads.push(Row::new(WT, "c/src", "before"));
    let listings = [StagedListing {
        id: "r1".into(), source: "py:b".into(), started: (UNIX_EPOCH, start), reads: vec![Row::new(WT, "b/src", "before")],
        evidence: Default::default(), unwatched_link: None,
    }];
    let mut work = WatchWork::default();
    work.receipts.push(QueuedReceipt {
        receipt: Receipt {
            node: "zone:b".into(), level: "zut".into(), code: "tree".into(), files: Default::default(),
            outside: Default::default(), tests: vec![], children: vec![], complete: true,
        },
        kept: vec![], previous: None, runs: 1..2, left_out: 0, left_files: 0,
    });
    let (_, withdrawn, saved) = work.settle_window((&Mixed, Duration::ZERO), &missing, &mut report, Some(start), &listings).unwrap();
    assert!(saved);
    assert_eq!(*withdrawals.0.lock().unwrap(), ["run:r1", "run:r3", "settle"]);
    assert_eq!(withdrawn.keys().copied().collect::<Vec<_>>(), [0, 2, 3]);
    assert_eq!(report.ran[1].result_id, "result-two");
    assert_eq!(work.receipts.len(), 1);
    assert_eq!(report.remaining, 3);
    assert_eq!(report.findings, [
        "the system lost reports of changes during the run; tests left: four, one, three (3).",
        "c/src changed while four ran; tests left: four (1).",
    ]);
}
