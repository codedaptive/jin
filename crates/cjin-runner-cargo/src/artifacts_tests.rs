// codechi:test zut
use crate::{artifacts::Artifacts, Cargo};
use cjin_cases::{JinConfig, TestCase, TestKind};
use cjin_execution::{Execution, TraceInputs};
use cjin_rows::{ReadRows, Row, RowSource, STAT, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const TOP: &str = "/nonexistent-unreadable-cargo";

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new(TOP) }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, match (kind, name) {
            ("stat", "target/denied") => "unreadable:",
            ("wt", "target/locked") => "unreadable:3:1.000000000",
            ("stat", "target/kept") => "f",
            ("stat", "target/gone") => "-",
            _ => panic!("unexpected read: {kind} {name}"),
        })
    }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
}

#[test]
fn register_keeps_an_unreadable_target_read_as_a_row_instead_of_refusing() {
    let top = Path::new(TOP);
    let config = JinConfig::default();
    let tracked = BTreeSet::new();
    let tracer = tracer_fake::Fake::new([]);
    let state = top.join("state");
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: &state,
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let cargo = Cargo::new(ctx);
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let launched = top.join("bin/harness");
    let mut failures = Vec::new();
    for (name, kind, refused, expected) in [
        ("denied", STAT, false, vec![Row::new("stat", "target/denied", "unreadable:")]),
        ("locked", WT, false, vec![Row::new("wt", "target/locked", "unreadable:3:1.000000000")]),
        ("kept", STAT, true, vec![]),
        ("gone", STAT, false, vec![]),
    ] {
        let path = top.join("target").join(name);
        let named = BTreeMap::new();
        let processes = BTreeMap::new();
        let created = BTreeSet::new();
        let writes = BTreeSet::new();
        let mut reads = BTreeSet::from([path.clone()]);
        let mut kinds = BTreeMap::from([(path.clone(), kind)]);
        let mut rows = Vec::new();
        let mut built = Vec::new();
        let mut programs = BTreeMap::new();
        let mut changed = None;
        let mut refusal = None;
        let mut inputs_not_known = Vec::new();
        let mut shared = BTreeSet::new();
        let trace = TraceInputs {
            code: None, stop: None, ended: None, named: &named, processes: &processes, created: &created, writes: &writes,
            reads: &mut reads, kinds: &mut kinds, rows: &mut rows, built: &mut built, programs: &mut programs,
            changed: &mut changed, refusal: &mut refusal, inputs_not_known: &mut inputs_not_known, shared: &mut shared,
        };
        let mut learned = BTreeSet::new();
        let registered = Artifacts::register(&artifacts, &cargo, &[&case], &launched, trace, &mut learned);
        assert!(registered.is_ok(), "{name}: register failed: {registered:?}");
        let attributed = refusal.as_deref().is_some_and(|text| text.contains("did not attribute"));
        if refusal.is_some() != refused || (refused && !attributed) || built != expected {
            failures.push(format!("{name}: refusal {refusal:?}, built {built:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
