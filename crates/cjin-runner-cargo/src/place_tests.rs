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
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: vec![], untracked: vec![], outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { None }
}

type Question = (String, Vec<String>, String, Instant);

fn check_ends(name: &str, calls: &[Question], after: Instant) {
    let expected = cjin_runner::ting_wait_end(None);
    assert!(expected <= after + Duration::from_secs(300));
    for (kind, _, under, end) in calls {
        assert_eq!(*end, expected, "{name}: {kind} under {under}");
    }
}

struct Fake {
    error: Option<TingError>,
    calls: Mutex<Vec<Question>>,
}

impl Ting for Fake {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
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
        Ok([(name.into(), Ok(vec![Declaration { path: path.into(), qualified: qualified.into() }]))].into())
    }
    fn mentioned_all(&self, names: &[String], under: &str, end: Instant) -> Result<Answer, TingError> {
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
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, end: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        self.calls.lock().unwrap().push(("declared".into(), names.into(), under.into(), end));
        if under == self.unindexed {
            return Err(self.error.clone());
        }
        Ok(names.iter().filter(|name| *name == "t1").map(|name| (name.clone(), Ok(vec![Declaration {
            path: "a/src/m.rs".into(), qualified: "m::t1".into(),
        }]))).collect())
    }
    fn mentioned_all(&self, names: &[String], under: &str, end: Instant) -> Result<Answer, TingError> {
        self.calls.lock().unwrap().push(("mentioned".into(), names.into(), under.into(), end));
        if under == self.unindexed {
            return Err(self.error.clone());
        }
        Ok(names.iter().filter(|name| *name == "t2").map(|name| (name.clone(), Ok(vec!["a/src/n.rs".into()]))).collect())
    }
}

type Answer = BTreeMap<String, Result<Vec<String>, NotReady>>;
type Said<'a> = Vec<(&'a str, &'a str, Result<Vec<String>, NotReady>)>;

fn whole(paths: &[&str]) -> Result<Vec<String>, NotReady> {
    Ok(paths.iter().map(|path| path.to_string()).collect())
}

fn cut() -> Result<Vec<String>, NotReady> {
    Err(NotReady::CutShort("answer cut short".into()))
}

fn table(said: &Said<'_>) -> BTreeMap<String, Answer> {
    let mut out: BTreeMap<String, Answer> = BTreeMap::new();
    for (under, name, answer) in said {
        out.entry(under.to_string()).or_default().insert(name.to_string(), answer.clone());
    }
    out
}

struct TableFake {
    declared: BTreeMap<String, Answer>,
    mentioned: BTreeMap<String, Answer>,
    asked: Mutex<Vec<(String, String)>>,
}

impl TableFake {
    fn answer(&self, kind: &str, names: &[String], under: &str) -> Answer {
        self.asked.lock().unwrap().push((kind.into(), under.into()));
        let table = if kind == "declared" { &self.declared } else { &self.mentioned };
        table.get(under).into_iter().flatten().filter(|(name, _)| names.contains(name)).map(|(name, at)| (name.clone(), at.clone())).collect()
    }
}

impl Ting for TableFake {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        Ok(self.answer("declared", names, under).into_iter().map(|(name, at)| {
            let at = at.map(|paths| paths.into_iter().map(|path| Declaration { path, qualified: name.clone() }).collect());
            (name, at)
        }).collect())
    }
    fn mentioned_all(&self, names: &[String], under: &str, _: Instant) -> Result<Answer, TingError> {
        Ok(self.answer("mentioned", names, under))
    }
}

#[test]
fn place_leaves_a_name_cut_short_unplaced_without_ting_not_ready() {
    let outside = ["a/src/lib.rs", "a/src/m.rs", "b/src/x.rs"];
    let alone = ["a/src/lib.rs", "a/src/m.rs", "a/src/n.rs"];
    let doubtful = ["a/tests/t.rs", "a/tests/m.rs", "a/tests/n.rs"];
    let paired = ["a/tests/t.rs", "a/tests/u.rs", "a/tests/m.rs", "a/tests/n.rs"];
    let both = whole(&["a/tests/m.rs", "a/tests/n.rs"]);
    let one = whole(&["a/tests/t.rs"]);
    let two = ["test/t", "test/u"];
    let pair = ["r:a/test/t::t3", "r:a/test/u::t3"];
    let asked_under = ["a/tests/t.rs", "a/tests/u.rs"];
    let rows: [(&str, &[&str], &[&str], &[&str], Said<'_>, Said<'_>, &[&str], &[&str]); 14] = [
        ("declared_cut_beside_whole", &outside, &["unit/a"], &["r:a/unit/a::t1"],
            vec![("a", "t1", whole(&["a/src/m.rs"])), ("b/src", "t1", cut())], vec![], &["a/src/"], &[]),
        ("mentioned_whole_after_cut", &outside, &["unit/a"], &["r:a/unit/a::t1"],
            vec![], vec![("a", "t1", cut()), ("b/src", "t1", whole(&["b/src/x.rs"]))], &["a/src/"], &[]),
        ("root_alone", &alone, &["unit/a"], &["r:a/unit/a::t1", "r:a/unit/a::t2"],
            vec![("a", "t1", cut()), ("a", "t2", whole(&["a/src/n.rs"]))], vec![], &["a/src/", "a/src/n.rs"], &[]),
        ("doubtful_whole", &doubtful, &["test/t"], &["r:a/test/t::t3"],
            vec![], vec![("a", "t3", both.clone()), ("a/tests/t.rs", "t3", one.clone())], &["a/tests/t.rs"], &["a/tests/t.rs"]),
        ("doubtful_cut", &doubtful, &["test/t"], &["r:a/test/t::t3"],
            vec![], vec![("a", "t3", both.clone()), ("a/tests/t.rs", "t3", cut())], &["a/tests/"], &["a/tests/t.rs"]),
        ("own_name_cut_module_declared", &alone, &["unit/a"], &["r:a/unit/a::m::t1"],
            vec![("a", "t1", cut()), ("a", "m", whole(&["a/src/m.rs"]))], vec![], &["a/src/"], &[]),
        ("own_name_cut_module_mentioned", &doubtful, &["test/t"], &["r:a/test/t::m::t1"],
            vec![], vec![("a", "t1", cut()), ("a", "m", one.clone())], &["a/tests/"], &[]),
        ("several_declared_module_cut", &doubtful, &["test/t"], &["r:a/test/t::m::t3"],
            vec![("a", "t3", both.clone()), ("a", "m", cut())], vec![("a", "t3", one.clone())], &["a/tests/"], &[]),
        ("several_declared_module_cut_holder", &doubtful, &["test/t"], &["r:a/test/t::m::t3"],
            vec![("a", "t3", both.clone()), ("a", "m", cut())], vec![("a", "m", one.clone())], &["a/tests/"], &[]),
        ("several_mentioned_module_cut", &doubtful, &["test/t"], &["r:a/test/t::m::t3"],
            vec![("a", "m", cut())], vec![("a", "t3", both.clone()), ("a", "m", one.clone())], &["a/tests/"], &[]),
        ("guess_yes_beside_cut", &paired, &two, &pair, vec![],
            vec![("a", "t3", both.clone()), ("a/tests/t.rs", "t3", cut()), ("a/tests/u.rs", "t3", whole(&["a/tests/u.rs"]))],
            &["a/tests/", "a/tests/u.rs"], &asked_under),
        ("guess_cut_beside_no", &paired, &two, &pair, vec![],
            vec![("a", "t3", both.clone()), ("a/tests/t.rs", "t3", cut()), ("a/tests/u.rs", "t3", whole(&["a/tests/m.rs"]))],
            &["a/tests/", "a/tests/"], &asked_under),
        ("guess_yes_beside_cut_swapped", &paired, &two, &pair, vec![],
            vec![("a", "t3", both.clone()), ("a/tests/t.rs", "t3", one), ("a/tests/u.rs", "t3", cut())],
            &["a/tests/t.rs", "a/tests/"], &asked_under),
        ("guess_cut_beside_no_swapped", &paired, &two, &pair, vec![],
            vec![("a", "t3", both), ("a/tests/t.rs", "t3", whole(&["a/tests/n.rs"])), ("a/tests/u.rs", "t3", cut())],
            &["a/tests/", "a/tests/"], &asked_under),
    ];
    let mut failures = Vec::new();
    for (name, compiled, harness, ids, declared, mentioned, expected, guesses) in rows {
        let result = std::panic::catch_unwind(|| {
            let fake = TableFake { declared: table(&declared), mentioned: table(&mentioned), asked: Mutex::new(Vec::new()) };
            let tracked: BTreeSet<String> = compiled.iter().map(|file| file.to_string()).collect();
            let config = JinConfig::default();
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let cargo = Cargo::new(ctx).with_ting(&fake);
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
            let harnesses: BTreeMap<String, BTreeSet<String>> = harness.iter().map(|h| (h.to_string(), tracked.clone())).collect();

            assert!(cargo.place(&runner, &ids, &harnesses).is_ok(), "{name}: place should succeed");
            let placed = cargo.placed.lock().unwrap();
            let got: Vec<Option<&str>> = ids.iter().map(|id| placed.get(id).map(String::as_str)).collect();
            assert_eq!(got, expected.iter().map(|file| Some(*file)).collect::<Vec<_>>(), "{name}: placements");
            drop(placed);
            assert_eq!(cargo.ting_not_ready(), None, "{name}: placement error");
            for guess in guesses {
                let asked = ("mentioned".to_string(), guess.to_string());
                assert!(fake.asked.lock().unwrap().contains(&asked), "{name}: question under {guess}");
            }
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn place_stops_on_nothing_indexed_unless_folder_is_left_out() {
    let root = TingError::NothingIndexedUnder("a".into());
    let text = TingError::NotReady(NotReady::Failed("Ting has nothing indexed under b/src.".into()));
    let base = ["a/src/lib.rs", "a/src/m.rs", "a/src/n.rs", "b/src/x.rs"].map(String::from);
    let mut all = base.to_vec();
    all.push("top.rs".into());
    let rows = [
        ("outside_root_left_out", vec!["b/src/x.rs".to_string()], "b/src", TingError::NothingIndexedUnder("b/src".into()), None, "a/src/m.rs", "a/src/n.rs"),
        ("top_left_out_dot", all.clone(), "", TingError::NothingIndexedUnder(".".into()), None, "a/src/m.rs", "a/src/n.rs"),
        ("top_left_out_empty", all, "", TingError::NothingIndexedUnder("".into()), None, "a/src/m.rs", "a/src/n.rs"),
        ("outside_root", vec![], "b/src", TingError::NothingIndexedUnder("b/src".into()), Some(TingError::NothingIndexedUnder("b/src".into())), "a/src/", "a/src/"),
        ("root", vec![], "a", root.clone(), Some(root), "a/src/", "a/src/"),
        ("text_only", vec![], "b/src", text.clone(), Some(text), "a/src/", "a/src/"),
    ];
    let mut failures = Vec::new();
    for (name, left_out, unindexed, error, expected_error, first, second) in rows {
        let result = std::panic::catch_unwind(|| {
            let fake = NothingIndexedFake { unindexed: unindexed.into(), error, calls: Mutex::new(Vec::new()) };
            let tracked: BTreeSet<String> = base.iter().chain(&left_out).cloned().collect();
            let config = JinConfig::default();
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let cargo = Cargo::new(ctx).with_ting(&fake).with_left_out(&left_out.into_iter().collect());
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let ids = vec!["r:a/unit/a::t1".into(), "r:a/unit/a::t2".into()];
            let harnesses = [("unit/a".into(), tracked.clone())].into();

            assert!(cargo.place(&runner, &ids, &harnesses).is_ok(), "{name}: place should succeed");
            let after = Instant::now();
            let placed = cargo.placed.lock().unwrap();
            assert_eq!(placed.get(&ids[0]).map(String::as_str), Some(first), "{name}: first placement");
            assert_eq!(placed.get(&ids[1]).map(String::as_str), Some(second), "{name}: second placement");
            drop(placed);
            assert_eq!(cargo.ting_not_ready(), expected_error, "{name}: placement error");
            let calls = fake.calls.lock().unwrap();
            check_ends(name, &calls, after);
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

struct DoubtfulFake {
    asked_under_guess: Mutex<Vec<String>>,
}

impl Ting for DoubtfulFake {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, _: &[String], _: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        Ok(BTreeMap::new())
    }
    fn mentioned_all(&self, names: &[String], under: &str, _: Instant) -> Result<Answer, TingError> {
        if under == "a/src" {
            self.asked_under_guess.lock().unwrap().extend_from_slice(names);
            return Err(TingError::NothingIndexedUnder(under.into()));
        }
        assert_eq!(under, "a");
        Ok([("t1".into(), Ok(vec!["a/src/m.rs".into(), "a/src/n.rs".into()]))].into())
    }
}

#[test]
fn place_passes_over_an_unindexed_doubtful_guess_only_when_left_out() {
    let tracked: BTreeSet<String> = ["a/src/m.rs".into(), "a/src/n.rs".into()].into();
    let rows = [
        ("left_out", tracked.clone(), None),
        ("not_left_out", BTreeSet::new(), Some(TingError::NothingIndexedUnder("a/src".into()))),
    ];
    let mut failures = Vec::new();
    for (name, left_out, expected_error) in rows {
        let result = std::panic::catch_unwind(|| {
            let fake = DoubtfulFake { asked_under_guess: Mutex::new(Vec::new()) };
            let config = JinConfig::default();
            let tracer = tracer_fake::Fake::new([]);
            let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let cargo = Cargo::new(ctx).with_ting(&fake).with_left_out(&left_out);
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let ids = ["r:a/unit/a::suite::t1".into()];
            let harnesses = [("unit/a".into(), tracked.clone())].into();

            assert!(cargo.place(&runner, &ids, &harnesses).is_ok(), "{name}: place should succeed");
            assert_eq!(fake.asked_under_guess.lock().unwrap().as_slice(), ["t1"], "{name}: guess query");
            assert_eq!(cargo.placed.lock().unwrap().get(&ids[0]).map(String::as_str), Some("a/src/"), "{name}: placement");
            assert_eq!(cargo.ting_not_ready(), expected_error, "{name}: placement error");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

struct CutFirst {
    calls: Mutex<Vec<Vec<String>>>,
}

impl Ting for CutFirst {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], _: &str, _: Instant) -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(names.to_vec());
        if calls.len() == 1 { return Err(TingError::NotReady(NotReady::CutShort("t1".into()))); }
        Ok(names.iter().filter_map(|name| {
            let (path, qualified) = match name.as_str() {
                "m" => ("a/src/m.rs", "m"),
                "t2" => ("a/src/n.rs", "n::t2"),
                _ => return None,
            };
            Some((name.clone(), Ok(vec![Declaration { path: path.into(), qualified: qualified.into() }])))
        }).collect())
    }
    fn mentioned_all(&self, _: &[String], _: &str, _: Instant) -> Result<Answer, TingError> {
        Ok(BTreeMap::new())
    }
}

#[test]
fn place_goes_on_past_a_cut_short_question() {
    let fake = CutFirst { calls: Mutex::new(Vec::new()) };
    let tracked: BTreeSet<String> = ["a/src/lib.rs".into(), "a/src/m.rs".into(), "a/src/n.rs".into()].into();
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source,
        state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let cargo = Cargo::new(ctx).with_ting(&fake);
    let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let ids = vec!["r:a/unit/a::m::t1".into(), "r:a/unit/b::t2".into()];
    let harnesses = [("unit/a".into(), tracked.clone()), ("unit/b".into(), tracked.clone())].into();

    cargo.place(&runner, &ids, &harnesses).unwrap();
    let placed = cargo.placed.lock().unwrap();
    assert_eq!(placed.get(&ids[0]).map(String::as_str), Some("a/src/"));
    assert_eq!(placed.get(&ids[1]).map(String::as_str), Some("a/src/n.rs"));
    assert_eq!(cargo.ting_not_ready(), None);
    assert!(fake.calls.lock().unwrap().iter().any(|names| names == &["t2"]));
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
                state: Path::new("/nonexistent-place-ting-error/state"), tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
            let cargo = Cargo::new(ctx).with_ting(&fake);
            let runner = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
            let ids = vec!["r:a/unit/a::m::t1".into(), "r:a/unit/a::n::t2".into()];
            let harnesses = [("unit/a".into(), tracked.clone())].into();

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
            check_ends(name, &calls, after);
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
