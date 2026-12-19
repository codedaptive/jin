// codechi:test zut
use crate::Cargo;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::Runner;
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use store_memory::Memory;

struct Source(Option<&'static str>);
impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-plan-places") }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row { Row::new(kind, name, "fixed") }
    fn current(&self, row: &Row) -> String {
        if self.0 == Some(row.name.as_str()) { "changed".into() } else { row.hash.clone() }
    }
    fn list_rows(&self, _: &str) -> Vec<Row> { vec![] }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { None }
}

struct Answers { error: Option<TingError>, calls: Mutex<Vec<String>> }
impl Ting for Answers {
    fn ready(&self) -> Result<(), NotReady> { panic!("ready must not be asked") }
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { panic!("unexpected question") }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("unexpected question") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("unexpected question") }
    fn declared_all(&self, names: &[String], _: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.calls.lock().unwrap().push("declared".into());
        if let Some(error) = &self.error { return Err(error.clone()); }
        let mut answers = BTreeMap::new();
        if names.iter().any(|name| name == "t") {
            answers.insert("t".into(), vec![Declaration { path: "a/lib/m.rs".into(), qualified: "m::t".into() }]);
        }
        Ok(answers)
    }
    fn mentioned_all(&self, _: &[String], _: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        self.calls.lock().unwrap().push("mentioned".into());
        Ok(BTreeMap::new())
    }
}

fn plan_places_from_kept_harnesses(
    store_enabled: bool, kept: bool, built_from: bool, changed: Option<&'static str>, id: &str,
    error: Option<TingError>, expected_unknown: bool, expected_file: Option<&str>, asked: bool,
) {
    let runner_config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let config = JinConfig { runners: vec![runner_config.clone()], ..Default::default() };
    let visible: BTreeSet<String> = ["a/lib/root.rs".into(), "a/lib/m.rs".into()].into();
    let tracer = tracer_fake::Fake::new([]);
    let store = Memory::default();
    let ting = Answers { error: error.clone(), calls: Mutex::new(vec![]) };
    let source = Source(changed);
    let ctx = Execution { config: &config, tracked: &visible, evaluator: &source, state: Path::new("/nonexistent-plan-places/state"), tracer: &tracer, tools: None, events: None };
    let runner = Cargo::new(ctx, &visible).with_ting(&ting);
    let runner = if store_enabled { runner.with_build_reads(&store) } else { runner };
    if kept { runner.keep_compiled("a", "unit/a", &visible, Some("a/lib/root.rs")); }
    if built_from {
        runner.keep_built_from("a", "unit/a", &[
            Row::new("wt", "a/lib/root.rs", "fixed"),
            Row::new("wt", "a/lib/m.rs", "fixed"),
            Row::new("wt", "a/Cargo.toml", "fixed"),
        ]);
    }
    let runner = Cargo::new(ctx, &visible).with_ting(&ting);
    let runner = if store_enabled { runner.with_build_reads(&store) } else { runner };
    let ids = vec![id.to_string()];
    let expected = if expected_unknown { ids.clone() } else { vec![] };
    assert_eq!(runner.plan_places(&runner_config, "a", &ids), expected);
    assert_eq!(runner.ting_not_ready(), error);
    assert_eq!(!ting.calls.lock().unwrap().is_empty(), asked);
    assert!(tracer.calls.lock().unwrap().is_empty());
    if let Some(file) = expected_file {
        let case = TestCase::parse(id, &runner_config).unwrap();
        assert_eq!(runner.file_of(&case).unwrap(), file);
    }
}

macro_rules! rows {
    ($( $name:ident: ($store:expr, $kept:expr, $built:expr, $changed:expr, $id:expr, $error:expr, $unknown:expr, $file:expr, $asked:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { plan_places_from_kept_harnesses($store, $kept, $built, $changed, $id, $error, $unknown, $file, $asked); })+
    };
}

rows! {
    placed: (true, true, true, None, "r:a/unit/a::m::t", None, false, Some("a/lib/m.rs"), true),
    ting_failed: (true, true, true, None, "r:a/unit/a::m::t", Some(TingError::Other("placement failed".into())), false, Some("a/lib/"), true),
    missing_harness: (true, false, false, None, "r:a/unit/a::m::t", None, true, None, false),
    doc: (true, false, false, None, "r:a/doc/a::src/lib.rs - example (line 1)", None, false, None, false),
    no_store: (false, true, true, None, "r:a/unit/a::m::t", None, true, None, false),
    edited_source: (true, true, true, Some("a/lib/m.rs"), "r:a/unit/a::m::t", None, true, None, false),
    no_built_from: (true, true, false, None, "r:a/unit/a::m::t", None, true, None, false),
    edited_manifest: (true, true, true, Some("a/Cargo.toml"), "r:a/unit/a::m::t", None, true, None, false),
}
