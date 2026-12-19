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
    fail_at: usize,
    calls: Mutex<Vec<(String, Vec<String>, String)>>,
}

impl Ting for Fake {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(("declared".into(), names.into(), under.into()));
        if let Some(error) = self.error.as_ref().filter(|_| calls.len() == self.fail_at) {
            return Err(error.clone());
        }
        let declarations = match under {
            "a" => vec![("t1", "a/src/m.rs", "m::t1"), ("n", "a/src/n.rs", "n"), ("second", "a/src/m.rs", "second")],
            "other" => vec![("late", "other/z.rs", "late"), ("second", "other/z.rs", "z::second")],
            _ => vec![],
        };
        Ok(declarations.into_iter()
            .filter(|(name, _, _)| names.iter().any(|n| n == name))
            .map(|(name, path, qualified)| (name.into(), vec![Declaration { path: path.into(), qualified: qualified.into() }]))
            .collect())
    }
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(("mentioned".into(), names.into(), under.into()));
        if let Some(error) = self.error.as_ref().filter(|_| calls.len() == self.fail_at) {
            return Err(error.clone());
        }
        if under != "a" { return Ok(BTreeMap::new()); }
        Ok([("maybe".into(), vec!["a/src/m.rs".into(), "a/src/n.rs".into(), "a/tests/a.rs".into()])].into())
    }
}

#[test]
fn place_keeps_answers_stops_and_returns_first_ting_error() {
    let rows = [
        ("no_index", Some(TingError::NotReady(NotReady::NoIndex)), 3),
        ("building", Some(TingError::NotReady(NotReady::NotYet(NotYetWhy::Building))), 3),
        ("stale", Some(TingError::NotReady(NotReady::Stale("changed".into()))), 3),
        ("not_found", Some(TingError::NotFound), 1),
        ("silent", Some(TingError::NotReady(NotReady::Silent(30))), 3),
        ("plain_text", Some(TingError::NotReady(NotReady::PlainText("invalid".into()))), 3),
        ("other_error", Some(TingError::Other("question failed".into())), 3),
        ("not_ready", Some(TingError::NotReady(NotReady::Failed("question failed".into()))), 3),
        ("second_declared_failure", Some(TingError::NotFound), 2),
        ("later_declaration", Some(TingError::NotFound), 3),
        ("ancestor_source", None, 4), ("two_targets", None, 4), ("answered", None, 4),
        ("no_ting", None, 0),
    ];
    let mut failures = Vec::new();
    for (name, error, count) in rows {
        let result = std::panic::catch_unwind(|| {
            let fake = Fake { fail_at: count, error: error.clone(), calls: Mutex::new(Vec::new()) };
            let visible: BTreeSet<String> = ["a/tests/a.rs", "a/src/m.rs", "a/src/n.rs", "other/z.rs"].map(String::from).into();
            let config = JinConfig::default();
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &config, tracked: &visible, evaluator: &Source,
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None };
            let cargo = Cargo::new(ctx, &visible);
            let cargo = if count == 0 { cargo } else { cargo.with_ting(&fake) };
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let mut ids = ["m::t1", "n::t2", "q::maybe", "q::missing"].map(|n| format!("r:a/test/a::{n}")).to_vec();
            let compiled = visible.iter().filter(|f| *f != "a/tests/a.rs").cloned().collect();
            let mut harnesses = BTreeMap::from([("test/a".into(), compiled)]);
            let mut names = vec!["m", "maybe", "missing", "n", "q", "t1", "t2"];
            if name == "later_declaration" {
                ids.push("r:a/test/a::late".into());
                names.insert(0, "late");
            }
            if name == "ancestor_source" {
                harnesses.insert("test/a".into(), ["shared.rs".into(), "a/src/m.rs".into(), "a/src/n.rs".into()].into());
            }
            if name == "two_targets" {
                harnesses.insert("test/a".into(), ["a/src/m.rs".into(), "a/src/n.rs".into()].into());
                harnesses.insert("test/b".into(), ["other/z.rs".into(), "a/src/n.rs".into()].into());
                ids.push("r:a/test/b::z::second".into());
                names.insert(5, "second");
                names.push("z");
            }
            cargo.place(&runner, &ids, &harnesses).unwrap();
            if error.is_some() {
                let later = String::from("r:a/unit/b::later");
                cargo.place(&runner, std::slice::from_ref(&later), &harnesses).unwrap();
                assert_eq!(cargo.placed.lock().unwrap()[&later], "a/src/", "{name}: later placement");
            }
            let names: Vec<String> = names.into_iter().map(String::from).collect();
            let [first, second] = if name == "ancestor_source" { ["", "a"] } else { ["a", "other"] };
            let calls: [(String, Vec<String>, String); 4] = [
                ("declared".into(), names.clone(), first.into()), ("declared".into(), names.clone(), second.into()),
                ("mentioned".into(), names.clone(), first.into()), ("mentioned".into(), names, second.into()),
            ];
            assert_eq!(*fake.calls.lock().unwrap(), calls[..count], "{name}: placement questions");
            assert_eq!(cargo.ting_not_ready(), error, "{name}: first error retained");
            if count == 0 {
                assert!(cargo.placed.lock().unwrap().is_empty());
                let case = cjin_cases::TestCase::parse(&ids[0], &runner).unwrap();
                assert_eq!(cargo.test_file(&case).unwrap(), "a/tests/");
                return;
            }
            let expected = match count {
                1 | 2 => ["a/tests/"; 4],
                3 => ["a/src/m.rs", "a/src/n.rs", "a/tests/", "a/tests/"],
                _ => ["a/src/m.rs", "a/src/n.rs", "a/tests/a.rs", "a/tests/"],
            };
            let placed = cargo.placed.lock().unwrap();
            if matches!(name, "later_declaration" | "two_targets") {
                assert_eq!(placed[&ids[4]], "other/z.rs", "{name}");
            }
            for (id, file) in ids.iter().zip(expected) {
                assert_eq!(placed[id], file, "{name}: {id}");
            }
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
