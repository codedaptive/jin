// codechi:test zut
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Files;

impl RowSource for Files {
    fn top(&self) -> &Path { Path::new("/work") }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, row: &Row) -> String { row.hash.clone() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
}

struct Store(Result<Option<Vec<Row>>, String>);

impl BuildReads for Store {
    fn programs(&self, _: &str) -> Result<BTreeSet<String>, String> { unreachable!() }
    fn learn_program(&self, _: &str, _: &str) -> Result<(), String> { unreachable!() }
    fn build_reads(&self, _: &str, _: &str) -> Result<Option<Vec<Row>>, String> { self.0.clone() }
    fn save_build_reads(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> { unreachable!() }
}

pub(crate) fn with_reads<T>(reply: Result<Option<Vec<Row>>, String>, check: impl FnOnce(&Cargo) -> T) -> T {
    with_store(reply, |cargo| check(&cargo))
}

pub(crate) fn with_read_only_reads<T>(reply: Result<Option<Vec<Row>>, String>, check: impl FnOnce(&Cargo) -> T) -> T {
    with_store(reply, |cargo| check(&cargo.read_only()))
}

fn with_store<T>(reply: Result<Option<Vec<Row>>, String>, check: impl FnOnce(Cargo) -> T) -> T {
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &Files,
        state: Path::new("/tmp"), tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
    };
    check(Cargo::new(ctx).with_build_reads(&Store(reply)))
}
