// codechi:test zut
use crate::Cargo;
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_runner::Runner;
use cjin_ting::{Declaration, NotReady, NotYetWhy, Passage, Reach, TestFile, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new("/nonexistent-place-ting-error") }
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

type Question = (String, Vec<String>, String, Instant);

fn check_ends(name: &str, calls: &[Question], before: Instant, after: Instant) {
    let budget = Duration::from_secs(300);
    let range = before + budget..=after + budget;
    for (kind, _, under, end) in calls {
        assert!(range.contains(end), "{name}: {kind} under {under}: {end:?} outside {range:?}");
    }
}

struct Fake {
    error: Option<TingError>,
    calls: Mutex<Vec<Question>>,
}

impl Ting for Fake {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(("declared".into(), names.into(), under.into(), end));
        let (name, path, qualified) = match calls.len() {
            1 => ("t1", "a/src/m.rs", "m::t1"),
            2 => {
                if let Some(error) = &self.error { return Err(error.clone()); }
                ("n", "a/src/n.rs", "n")
            }
            _ => return Ok(BTreeMap::new()),
        };
        Ok([(name.into(), vec![Declaration { path: path.into(), qualified: qualified.into() }])].into())
    }
    fn mentioned_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        self.calls.lock().unwrap().push(("mentioned".into(), names.into(), under.into(), end));
        Ok(BTreeMap::new())
    }
}

struct NothingIndexedFake {
    unindexed: String,
    error: TingError,
    calls: Mutex<Vec<Question>>,
}

impl Ting for NothingIndexedFake {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.calls.lock().unwrap().push(("declared".into(), names.into(), under.into(), end));
        if under == self.unindexed {
            return Err(self.error.clone());
        }
        Ok(names.iter().filter(|name| *name == "t1").map(|name| (name.clone(), vec![Declaration {
            path: "a/src/m.rs".into(), qualified: "m::t1".into(),
        }])).collect())
    }
    fn mentioned_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        self.calls.lock().unwrap().push(("mentioned".into(), names.into(), under.into(), end));
        if under == self.unindexed {
            return Err(self.error.clone());
        }
        Ok(names.iter().filter(|name| *name == "t2").map(|name| (name.clone(), vec!["a/src/n.rs".into()])).collect())
    }
}

#[test]
fn place_skips_nothing_indexed_under_a_folder_outside_the_root_only() {
    let root = TingError::NothingIndexedUnder("a".into());
    let text = TingError::NotReady(NotReady::Failed("Ting has nothing indexed under b/src.".into()));
    let rows = [
        ("outside_root", "b/src", TingError::NothingIndexedUnder("b/src".into()), None, "a/src/m.rs", "a/src/n.rs"),
        ("root", "a", root.clone(), Some(root), "a/src/", "a/src/"),
        ("text_only", "b/src", text.clone(), Some(text), "a/src/", "a/src/"),
    ];
    let mut failures = Vec::new();
    for (name, unindexed, error, expected_error, first, second) in rows {
        let result = std::panic::catch_unwind(|| {
            let fake = NothingIndexedFake { unindexed: unindexed.into(), error, calls: Mutex::new(Vec::new()) };
            let tracked: BTreeSet<String> = ["a/src/lib.rs".into(), "a/src/m.rs".into(), "a/src/n.rs".into(), "b/src/x.rs".into()].into();
            let config = JinConfig::default();
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None };
            let cargo = Cargo::new(ctx).with_ting(&fake);
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let ids = vec!["r:a/unit/a::t1".into(), "r:a/unit/a::t2".into()];
            let harnesses = [("unit/a".into(), tracked.clone())].into();

            let before = Instant::now();
            assert!(cargo.place(&runner, &ids, &harnesses).is_ok(), "{name}: place should succeed");
            let after = Instant::now();
            let placed = cargo.placed.lock().unwrap();
            assert_eq!(placed.get(&ids[0]).map(String::as_str), Some(first), "{name}: first placement");
            assert_eq!(placed.get(&ids[1]).map(String::as_str), Some(second), "{name}: second placement");
            drop(placed);
            assert_eq!(cargo.ting_not_ready(), expected_error, "{name}: placement error");
            let calls = fake.calls.lock().unwrap();
            check_ends(name, &calls, before, after);
            let asked = |method| calls.iter().any(|(kind, _, under, _)| kind == method && under == unindexed);
            assert!(asked("declared"), "{name}: missing declaration query");
            if expected_error.is_none() {
                assert!(asked("mentioned"), "{name}: missing mention query");
            }
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn place_keeps_answers_stops_and_returns_first_ting_error() {
    let rows = [
        ("no_index", Some(TingError::NotReady(NotReady::NoIndex)), "a/src/"),
        ("building", Some(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building))), "a/src/"),
        ("stale", Some(TingError::NotReady(NotReady::Stale("changed".into()))), "a/src/"),
        ("not_found", Some(TingError::NotFound), "a/src/"),
        ("silent", Some(TingError::NotReady(NotReady::Silent(30))), "a/src/"),
        ("plain_text", Some(TingError::NotReady(NotReady::PlainText("invalid".into()))), "a/src/"),
        ("other_error", Some(TingError::Other("question failed".into())), "a/src/"),
        ("not_ready", Some(TingError::NotReady(NotReady::Failed("question failed".into()))), "a/src/"),
        ("all_answered", None, "a/src/n.rs"),
    ];
    let mut failures = Vec::new();
    for (name, error, b_file) in rows {
        let result = std::panic::catch_unwind(|| {
            let fake = Fake { error: error.clone(), calls: Mutex::new(Vec::new()) };
            let tracked: BTreeSet<String> = ["a/src/lib.rs".into(), "a/src/m.rs".into(), "a/src/n.rs".into()].into();
            let config = JinConfig::default();
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None };
            let cargo = Cargo::new(ctx).with_ting(&fake);
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let ids = vec!["r:a/unit/a::m::t1".into(), "r:a/unit/a::n::t2".into()];
            let harnesses = [("unit/a".into(), tracked.clone())].into();

            let before = Instant::now();
            let result = cargo.place(&runner, &ids, &harnesses);
            let after = Instant::now();
            assert!(result.is_ok(), "{name}: place should succeed, got {result:?}");
            let placed = cargo.placed.lock().unwrap();
            assert_eq!(placed.get(&ids[0]).map(String::as_str), Some("a/src/m.rs"), "{name}: first placement");
            assert_eq!(placed.get(&ids[1]).map(String::as_str), Some(b_file), "{name}: second placement");
            drop(placed);
            assert_eq!(cargo.ting_not_ready(), error, "{name}: placement error");
            if error.is_some() {
                let later = String::from("r:a/unit/a::later");
                cargo.place(&runner, std::slice::from_ref(&later), &harnesses).unwrap();
                assert_eq!(cargo.placed.lock().unwrap().get(&later).map(String::as_str), Some("a/src/"), "{name}: later placement");
                assert_eq!(cargo.ting_not_ready(), error, "{name}: first error retained");
            }
            let calls = fake.calls.lock().unwrap();
            check_ends(name, &calls, before, after);
            let questions: Vec<_> = calls.iter().map(|(kind, names, under, _)| (kind.as_str(), names.as_slice(), under.as_str())).collect();
            assert_eq!(questions, vec![
                ("declared", &["t1".to_string(), "t2".to_string()][..], "a"),
                ("declared", &["n".to_string()][..], "a"),
            ], "{name}: placement questions");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
