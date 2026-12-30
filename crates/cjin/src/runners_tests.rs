// codechi:test zut
use super::{Context, MissingReads, Runners};
use ccsrv_db::OpenMode;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence};
use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, SystemTime};

struct Walk {
    seconds: AtomicU64,
    walk_secs: u64,
}

impl RowSource for Walk {
    fn top(&self) -> &Path { Path::new("/nonexistent/jin") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "h1") }
    fn current(&self, _: &Row) -> String { "h1".into() }
    fn list_rows(&self, _: &str) -> Vec<Row> {
        self.seconds.fetch_add(self.walk_secs, Relaxed);
        Vec::new()
    }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> { None }
}

struct NoTing;

impl Ting for NoTing {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { Err(TingError::Other("offline".into())) }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { Err(TingError::Other("offline".into())) }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { Err(TingError::Other("offline".into())) }
}

#[test]
fn runner_listing_spends_the_stored_result_check_budget() {
    for (walk_secs, expected) in [(61, "unchecked"), (0, "h1")] {
        let stand_in = Walk { seconds: AtomicU64::new(0), walk_secs };
        let clock = || Duration::from_secs(stand_in.seconds.load(Relaxed));
        let bounded = cjin_procedure::BoundedRows::new(&stand_in, &clock, cjin_procedure::CHECK_BUDGET);
        let top = stand_in.top();
        let tracked = BTreeSet::new();
        let visible = BTreeSet::new();
        let ctx = Context {
            repo: cjin_repo::Repo { top: top.into(), id: Some("test".into()) },
            config: cjin_cases::JinConfig::default(),
            failed: Default::default(),
            evaluator: crate::context::RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
                top, cjin_tree::CommitTree::from_paths(visible.iter()), &tracked,
            )),
            tracked,
            left_out: BTreeSet::new(),
            state_folder: top.join("state"),
            name: Some("test".into()),
            state: Some(top.join("state/test")),
            tools: None,
        };
        let store = store_memory::Memory::default();
        let call = crate::store_call::StoreCall::new();
        let reads = MissingReads::new(&store, &call, OpenMode::ReadOnly);
        let events = |_| cjin_rows::WatchedChanges::default();
        let runners = Runners::new(&ctx, &bounded, &reads, &events, Some(&NoTing), true, crate::look_permit::look_permit());
        assert!(std::ptr::addr_eq(runners.swift.ctx.evaluator as *const (dyn RowSource + Sync), &bounded as *const _));
        assert!(std::ptr::addr_eq(runners.python.ctx.evaluator as *const (dyn RowSource + Sync), &bounded as *const _));
        runners.swift.ctx.evaluator.list_rows("a");
        assert_eq!(bounded.checked_now("wt", "a/x.rs"), expected, "walk_secs={walk_secs}");
    }
}
