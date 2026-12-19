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
use std::time::SystemTime;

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

struct Fake {
    error: Option<TingError>,
    calls: Mutex<Vec<(String, Vec<String>, String)>>,
}

impl Ting for Fake {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(("declared".into(), names.into(), under.into()));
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
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        self.calls.lock().unwrap().push(("mentioned".into(), names.into(), under.into()));
        Ok(BTreeMap::new())
    }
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

            let result = cargo.place(&runner, &ids, &harnesses);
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
            assert_eq!(*fake.calls.lock().unwrap(), vec![
                ("declared".into(), vec!["t1".into(), "t2".into()], "a".into()),
                ("declared".into(), vec!["n".into()], "a".into()),
            ], "{name}: placement questions");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

struct Capped;

impl Ting for Capped {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        if names.iter().any(|name| name == "t3" || name == "big") {
            return Err(TingError::NotReady(NotReady::CutShort("300 hits".into())));
        }
        Ok(names.iter().map(|name| {
            let declaration = match name.as_str() {
                "t1" => Some(("a/src/m.rs", "m::t1")),
                "t2" => Some(("a/src/n.rs", "n::t2")),
                _ => None,
            };
            let found = declaration.into_iter()
                .filter(|(path, _)| under.is_empty() || *path == under || path.starts_with(&format!("{under}/")))
                .map(|(path, qualified)| Declaration { path: path.into(), qualified: qualified.into() }).collect();
            (name.clone(), found)
        }).collect())
    }
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        Ok(self.declared_all(names, under)?.into_iter()
            .map(|(name, declarations)| (name, declarations.into_iter().map(|d| d.path).collect())).collect())
    }
}

#[test]
fn place_leaves_a_name_past_the_cap_unplaced_and_keeps_ting() {
    let tracked: BTreeSet<String> = ["a/src/lib.rs".into(), "a/src/m.rs".into(), "a/src/n.rs".into(), "a/src/big.rs".into()].into();
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
        state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None };
    let cargo = Cargo::new(ctx).with_ting(&Capped);
    let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let ids = vec!["r:a/unit/a::m::t1".into(), "r:a/unit/a::n::t2".into(), "r:a/unit/a::big::t3".into()];
    let harnesses = [("unit/a".into(), tracked.clone())].into();

    let result = cargo.place(&runner, &ids, &harnesses);
    assert!(result.is_ok(), "place should succeed, got {result:?}");
    let placed = cargo.placed.lock().unwrap();
    assert_eq!(placed.get(&ids[0]).map(String::as_str), Some("a/src/m.rs"));
    assert_eq!(placed.get(&ids[1]).map(String::as_str), Some("a/src/n.rs"));
    assert_eq!(placed.get(&ids[2]).map(String::as_str), Some("a/src/"));
    drop(placed);
    assert_eq!(cargo.ting_not_ready(), None);
}

struct PlacementQuestions;

impl Ting for PlacementQuestions {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }

    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        if under == "a" && names.iter().any(|n| matches!(n.as_str(), "capped" | "mounted")) {
            return Err(TingError::NotReady(NotReady::CutShort("limit".into())));
        }
        Ok(names.iter().filter_map(|name| {
            let path = match (under, name.as_str()) {
                ("a", "module") => "a/src/module.rs",
                ("outside", "mounted") => "outside/mounted.rs",
                _ => return None,
            };
            Some((name.clone(), vec![Declaration { path: path.into(), qualified: name.clone() }]))
        }).collect())
    }

    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        names.iter().map(|name| {
            let paths = match (under, name.as_str()) {
                ("a", "written" | "holder_cut") | ("a/src", "doubt") => return Err(TingError::NotReady(NotReady::CutShort("limit".into()))),
                ("a/src", "broken") => return Err(TingError::Other("guess failed".into())),
                ("a", "holder") => vec!["a/tests/suite.rs".into()],
                ("a", "clear") => vec!["a/src/module.rs".into()],
                ("a", "doubt" | "broken" | "resolved") => vec!["a/src/module.rs".into(), "a/src/lib.rs".into()],
                ("a/src", "resolved") => vec!["a/src".into()],
                _ => vec![],
            };
            Ok((name.clone(), paths))
        }).collect()
    }
}

#[test]
fn place_respects_cut_names_across_questions_and_folders() {
    let tracked: BTreeSet<String> = ["a/src/lib.rs", "a/src/module.rs", "a/tests/suite.rs", "outside/mounted.rs"]
        .into_iter().map(String::from).collect();
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let rows = [
        ("module answered", "unit/a", "module::capped", "a/src/", "module::other", "a/src/module.rs", None),
        ("written cut before holder guess", "test/suite", "holder::written", "a/tests/", "clear", "a/src/module.rs", None),
        ("written holder cut", "unit/a", "holder_cut::clear", "a/src/", "module::other", "a/src/module.rs", None),
        ("doubtful split", "unit/a", "doubt", "a/src/", "resolved", "a/src", None),
        ("doubtful error", "unit/a", "broken", "a/src/", "clear", "a/src/module.rs", Some(TingError::Other("guess failed".into()))),
        ("mounted answer", "unit/a", "mounted", "a/src/", "clear", "a/src/module.rs", None),
    ];
    for (row, harness, first, first_file, second, second_file, error) in rows {
        let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
            state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None };
        let cargo = Cargo::new(ctx).with_ting(&PlacementQuestions);
        let ids = [first, second].map(|name| format!("r:a/{harness}::{name}"));
        cargo.place(&runner, &ids, &[(harness.into(), tracked.clone())].into()).unwrap();
        assert_eq!(cargo.ting_not_ready(), error, "{row}");
        let placed = cargo.placed.lock().unwrap();
        assert_eq!(placed[&ids[0]], first_file, "{row}: {first}");
        assert_eq!(placed[&ids[1]], second_file, "{row}: {second}");
    }
}
