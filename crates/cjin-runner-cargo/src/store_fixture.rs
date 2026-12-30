// codechi:test zut
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

struct Files<'a> { changed: &'a [&'a str] }

impl RowSource for Files<'_> {
    fn top(&self) -> &Path { Path::new("/work") }
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed-hash") }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, row: &Row) -> String {
        if self.changed.contains(&row.name.as_str()) { "now".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

struct Store {
    memory: Memory,
    reply: Option<Result<Option<Vec<Row>>, String>>,
}

impl BuildReads for Store {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> { self.memory.programs(test) }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> { self.memory.learn_program(test, program) }
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        match &self.reply {
            Some(reply) => reply.clone(),
            None => self.memory.build_reads(unit, artifact),
        }
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.memory.save_build_reads(unit, artifact, rows)
    }
    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> { self.memory.build_writes(unit) }
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.memory.save_build_writes(unit, files)
    }
}

#[test]
fn build_reads_contract() {
    cjin_store_contract::build_reads_suite(|| Store { memory: Memory::default(), reply: None });
}

pub(crate) fn with_reads<T>(reply: Result<Option<Vec<Row>>, String>, check: impl FnOnce(&Cargo) -> T) -> T {
    with_store(reply, &BTreeSet::new(), &[], |cargo| check(&cargo))
}

pub(crate) fn with_tracked_reads<T>(reply: Result<Option<Vec<Row>>, String>, tracked: &BTreeSet<String>, changed: &[&str], check: impl FnOnce(&Cargo) -> T) -> T {
    with_store(reply, tracked, changed, |cargo| check(&cargo))
}

pub(crate) fn with_read_only_reads<T>(reply: Result<Option<Vec<Row>>, String>, check: impl FnOnce(&Cargo) -> T) -> T {
    with_store(reply, &BTreeSet::new(), &[], |cargo| check(&cargo.read_only()))
}

fn with_store<T>(reply: Result<Option<Vec<Row>>, String>, tracked: &BTreeSet<String>, changed: &[&str], check: impl FnOnce(Cargo) -> T) -> T {
    let ctx = Execution {
        config: &JinConfig::default(), tracked, evaluator: &Files { changed },
        state: Path::new("/tmp"), tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    check(Cargo::new(ctx).with_build_reads(&Store { memory: Memory::default(), reply: Some(reply) }))
}
