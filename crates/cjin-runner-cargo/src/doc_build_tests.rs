// codechi:test zut
use crate::{workspace_meta::workspace_of, Cargo, CargoBuild};
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

#[test]
fn a_cached_doc_build_fault_names_each_callers_reason() {
    let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { over_limit: true, ..Default::default() }]);
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &Source, state: Path::new("/repo/state"),
        tracer: &tracer, tools: None, events: None,
    };
    let store = store_memory::Memory::default();
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let meta = serde_json::json!({"target_directory": "/repo/target", "packages": [
        {"id": "sample-id", "name": "sample", "manifest_path": "/repo/sample/Cargo.toml", "targets": []}
    ]});
    runner.metadata.lock().unwrap().insert(workspace_of(&runner, "sample"), Arc::new(meta));
    let build = CargoBuild { workspace: "/repo/sample".into(), target_dir: "/repo/target".into(), ..CargoBuild::default() };
    for reason in ["listing-timeout", "build-timeout"] {
        let error = runner.doc_build("sample", &build, reason).unwrap_err();
        assert!(error.contains(&format!("\ntool fault: {reason}; ")), "{reason}: {error}");
    }
    assert_eq!(tracer.calls.lock().unwrap().len(), 1);
}
