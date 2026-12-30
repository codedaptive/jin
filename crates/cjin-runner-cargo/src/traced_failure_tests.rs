use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, LIST, WT};
use cjin_runner::{ListingError, RunFault, StepFault};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Instant, SystemTime};

#[derive(Default)]
struct Source {
    reads: Vec<Row>,
    listing: Vec<Row>,
    comparisons: Mutex<Vec<(Vec<Row>, Option<RunEvidence>)>>,
    failed_reads: Mutex<Vec<BTreeSet<PathBuf>>>,
    created: Mutex<Vec<BTreeSet<PathBuf>>>,
}

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "hash") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { self.listing.clone() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        failed: &BTreeSet<PathBuf>, _: &BTreeSet<String>, created: &BTreeSet<PathBuf>) -> ReadRows {
        self.failed_reads.lock().unwrap().push(failed.clone());
        self.created.lock().unwrap().push(created.clone());
        ReadRows { rows: self.reads.clone(), untracked: vec![], outputs: Default::default() }
    }
    fn changed_since(&self, rows: &[Row], _: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        self.comparisons.lock().unwrap().push((rows.to_vec(), evidence.cloned()));
        None
    }
}

fn with_failure(source: &Source, run: impl FnOnce(&crate::Cargo<'_>, StepFault)) {
    let config = cjin_cases::JinConfig::default();
    let tracked = BTreeSet::new();
    let tracer = tracer_fake::Fake::new([]);
    let ctx = cjin_execution::Execution {
        config: &config, tracked: &tracked, evaluator: source, state: Path::new("/repo/state"),
        tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    run(&crate::Cargo::new(ctx), StepFault::Run(RunFault::Failed("failed".into())));
}

#[test]
fn traced_failure_forwards_stashed_mutations_and_failed_reads_separately() {
    let source = Source { reads: vec![Row::new(WT, "src/input", "hash")], ..Default::default() };
    let evidence = RunEvidence {
        created: [PathBuf::from("/repo/created")].into(),
        removed: [PathBuf::from("/repo/removed")].into(),
        renamed: [(PathBuf::from("/repo/to"), PathBuf::from("/repo/from"))].into(),
        unresolved: [PathBuf::from("/repo/from")].into(),
    };
    let failed = BTreeSet::from([PathBuf::from("/repo/failed-read")]);
    with_failure(&source, |cargo, fault| {
        cargo.failed_reads.lock().unwrap().insert("r".into(), crate::failed_reads::FailedReads {
            fault: fault.clone(), started: SystemTime::UNIX_EPOCH,
            reads: [PathBuf::from("/repo/src/input")].into(), kinds: Default::default(),
            evidence: evidence.clone(), unresolved: failed.clone(),
        });
        let (error, retained) = cargo.traced_failure("r", &fault);
        assert_eq!(retained.as_deref(), Some(&evidence));
        assert_eq!(error, Some(ListingError::Failed {
            message: "failed".into(), reads: vec![Row::new(WT, "src/input", "hash")],
        }));
    });
    assert_eq!(*source.comparisons.lock().unwrap(), vec![(source.reads.clone(), Some(evidence.clone()))]);
    assert_eq!(*source.failed_reads.lock().unwrap(), vec![failed]);
    assert_eq!(*source.created.lock().unwrap(), vec![evidence.created]);
}

#[test]
fn metadata_lock_reaches_both_listing_comparisons_but_not_traced_reads() {
    let source = Source {
        reads: vec![Row::new(LIST, "ws", "workspace")],
        listing: vec![Row::new(LIST, "ws/pkg", "package")], ..Default::default()
    };
    let lock = RunEvidence { created: ["/repo/ws/Cargo.lock".into()].into(), ..Default::default() };
    let trace = RunEvidence { created: ["/repo/ws/generated".into()].into(), ..Default::default() };
    let merged = RunEvidence { created: ["/repo/ws/generated".into(), "/repo/ws/Cargo.lock".into()].into(), ..Default::default() };
    with_failure(&source, |cargo, fault| {
        cargo.workspaces.lock().unwrap().insert("ws/pkg".into(), Ok("/repo/ws".into()));
        cargo.own_locks.lock().unwrap().insert("ws/Cargo.lock".into(), cjin_execution::OwnWrite {
            hash: "lock".into(), mode: 0o644, ended: SystemTime::UNIX_EPOCH,
        });
        cargo.failed_reads.lock().unwrap().insert("ws/pkg".into(), crate::failed_reads::FailedReads {
            fault: fault.clone(), started: SystemTime::UNIX_EPOCH, reads: ["/repo/ws".into()].into(),
            kinds: [("/repo/ws".into(), LIST)].into(), evidence: trace.clone(), unresolved: Default::default(),
        });
        let fail = || cargo.failed_listing_build("ws/pkg", SystemTime::UNIX_EPOCH, Instant::now(), fault.clone());
        assert!(matches!(fail(), ListingError::Failed { .. }));
        assert_eq!(fail(), ListingError::Fatal("failed".into()));
    });
    assert_eq!(*source.created.lock().unwrap(), vec![trace.created]);
    assert_eq!(*source.comparisons.lock().unwrap(), vec![
        (source.reads, Some(merged.clone())),
        (source.listing.clone(), Some(merged)),
        (source.listing, Some(lock)),
    ]);
}
