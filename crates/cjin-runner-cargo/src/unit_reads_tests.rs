// codechi:test zut
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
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
        &self, reads: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        let mut inputs = ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() };
        for path in reads {
            let name = path.strip_prefix(self.top()).unwrap().to_str().unwrap();
            if tracked.contains(name) {
                inputs.rows.push(self.now(WT, name));
            } else {
                inputs.untracked.push(name.into());
            }
        }
        inputs
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

#[test]
fn unit_reads_name_files_outside_the_tracked_set() {
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &BTreeSet::from(["lib.rs".into()]),
        evaluator: &Source, state: Path::new("/repo/state"),
        tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    for (path, expected) in [("/repo/new.rs", vec!["new.rs"]), ("/repo/lib.rs", vec![])] {
        let reads = BTreeSet::from([path.into()]);
        let inputs = runner.unit_reads(&reads, &BTreeMap::from([(path.into(), WT)]), &BTreeSet::new());
        assert_eq!(inputs.untracked, expected, "{path}");
    }
}
