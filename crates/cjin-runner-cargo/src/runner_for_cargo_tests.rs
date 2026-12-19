// codechi:test zit
use super::Cargo;
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::{ListingError, Runner};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Source(PathBuf);

impl RowSource for Source {
    fn top(&self) -> &Path { &self.0 }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, root: &str) -> Vec<Row> { vec![Row::new(cjin_rows::LIST, root, "fixed")] }
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

#[test]
fn failed_listing_reads() {
    let top = tempfile::tempdir().unwrap();
    std::fs::create_dir(top.path().join("a")).unwrap();
    std::fs::write(top.path().join("a/Cargo.toml"), "").unwrap();
    for (case, build_error) in [
        ("other build errors pass through", ListingError::Fatal("4:cargo is not installed".into())),
        ("failed build reads include the root walk", ListingError::Failed {
            message: "Cargo build failed: x".into(),
            reads: vec![Row::new("wt", "a/src/lib.rs", "fixed")],
        }),
    ] {
        let config = JinConfig::default();
        let tracked = BTreeSet::new();
        let tracer = tracer_fake::Fake::new([]);
        let source = Source(top.path().to_path_buf());
        let state = top.path().join("state");
        let ctx = Execution {
            config: &config, tracked: &tracked, evaluator: &source, state: &state,
            tracer: &tracer, tools: None, events: None,
        };
        let cargo = Cargo::new(ctx, &tracked);
        cargo.builds.lock().unwrap().insert("a".into(), Err(build_error.into()));
        let runner = RunnerConfig { name: "cargo".into(), kind: "cargo".into(), roots: vec![], program: None };
        let error = cargo.list_collected(&runner, "a").err().expect(case);
        match (case, error) {
            ("other build errors pass through", ListingError::Fatal(message)) => {
                assert_eq!(message, "4:cargo is not installed", "{case}");
            }
            ("failed build reads include the root walk", ListingError::Failed { message, reads }) => {
                assert_eq!(message, "Cargo build failed: x", "{case}");
                assert_eq!(reads, vec![Row::new("wt", "a/src/lib.rs", "fixed"), Row::new("list", "a", "fixed")], "{case}");
            }
            (_, error) => panic!("{case}: unexpected error {error:?}"),
        }
    }
}
