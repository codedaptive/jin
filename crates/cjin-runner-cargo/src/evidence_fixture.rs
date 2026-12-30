use cjin_rows::{ReadRows, Row, RowSource, RunEvidence};
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, sync::Mutex, time::SystemTime};

#[derive(Default)]
pub(crate) struct RecordingRows {
    pub calls: Mutex<Vec<(Vec<Row>, SystemTime, Option<RunEvidence>)>>,
    pub changed: Option<String>,
}

impl RowSource for RecordingRows {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "hash") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, root: &str) -> Vec<Row> { vec![Row::new("list", root, "listing-hash")] }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: Default::default() }
    }
    fn changed_since(&self, rows: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        self.calls.lock().unwrap().push((rows.to_vec(), started, evidence.cloned()));
        self.changed.clone()
    }
}

pub(crate) fn evidence(path: &str) -> RunEvidence {
    RunEvidence { created: [PathBuf::from(path)].into(), ..Default::default() }
}

pub(crate) fn with_cargo(source: &RecordingRows, run: impl FnOnce(&crate::Cargo<'_>)) {
    let config = cjin_cases::JinConfig::default();
    let tracked = BTreeSet::new();
    let tracer = tracer_fake::Fake::new([]);
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let ctx = cjin_execution::Execution {
        config: &config, tracked: &tracked, evaluator: source, state: Path::new("/repo/state"),
        tracer: &tracer, tools: None, events: None, permit: &permit,
    };
    run(&crate::Cargo::new(ctx));
}
