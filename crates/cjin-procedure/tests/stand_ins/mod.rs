// codechi:test zut
//! A small repository behind the stand-ins: zones `a` and `b`, a file in no zone, tests at three levels.
use cjin_cases::{JinConfig, RunnerConfig, ZoneConfig};
use cjin_procedure::{prove, Ask, Proved, Runners, World};
use cjin_repo::FileStates;
use cjin_report::Report;
use cjin_rows::{ReadRows, Row, RowSource, WT};
use cjin_runner::{RunError, Runner, TestRun};
use cjin_ting::{Note, Reach, TestFile};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use store_memory::Memory;

/// The test files and their declared levels.
pub const TESTS: [(&str, &str); 5] = [
    ("a/test_one.py", "zut"), ("a/test_three.py", "zut"), ("a/test_two.py", "zit"), ("b/test_b.py", "zut"), ("top/test_all.py", "rit"),
];

/// The id of the one test in `file`.
pub fn id(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap().trim_end_matches(".py");
    format!("py:{file}::{name}")
}

/// The repository, the answers of Ting and the runner, and the store, kept across proofs.
pub struct Repo {
    pub states: BTreeMap<String, String>,
    pub base: BTreeMap<String, String>,
    pub undeclared: Vec<String>,
    pub reaches: BTreeMap<String, Vec<String>>,
    pub notes: Vec<Note>,
    pub outcomes: BTreeMap<String, String>,
    pub store: Memory,
}

impl Repo {
    /// Everything committed at its first state; `a/src.py` reaches the tests of zone `a` and the repository's test,
    /// `b/src.py` those of zone `b`, except `a/test_three.py`, which nothing reaches. Every test passes.
    pub fn new() -> Repo {
        let mut states: BTreeMap<String, String> =
            ["a/src.py", "b/src.py", "Makefile"].iter().map(|f| (f.to_string(), "1".to_string())).collect();
        states.extend(TESTS.iter().map(|(f, _)| (f.to_string(), "1".to_string())));
        let reaches = [
            ("a/src.py".to_string(), vec!["a/test_one.py".to_string(), "a/test_two.py".into(), "top/test_all.py".into()]),
            ("b/src.py".to_string(), vec!["b/test_b.py".to_string(), "top/test_all.py".into()]),
        ].into();
        let outcomes = TESTS.iter().map(|(f, _)| (id(f), "pass".to_string())).collect();
        Repo { base: states.clone(), states, undeclared: Vec::new(), reaches, notes: Vec::new(), outcomes, store: Memory::default() }
    }

    /// Edits `file` in the worktree.
    pub fn edit(&mut self, file: &str, state: &str) {
        self.states.insert(file.into(), state.into());
    }

    /// Proves at `level` with `--base HEAD`, and `zone`, `plan` and `full` as given.
    pub fn prove(&self, level: &str, zone: Option<&str>, plan: bool, full: bool) -> (Report, Result<Proved, String>) {
        let mut config = JinConfig {
            levels: ["zut", "zit", "rit"].map(String::from).to_vec(),
            zones: ["a", "b"].iter().map(|z| ZoneConfig { name: z.to_string(), paths: vec![z.to_string()] }).collect(),
            ..JinConfig::default()
        };
        let roots = ["a", "b", "top"].iter().map(|r| (*r).into()).collect();
        config.runners.push(RunnerConfig { name: "py".into(), kind: "pytest".into(), roots, program: None });
        let mut files: Vec<TestFile> = TESTS.iter().map(|(f, l)| TestFile { path: f.to_string(), level: Some(l.to_string()) }).collect();
        files.extend(self.undeclared.iter().map(|f| TestFile { path: f.clone(), level: None }));
        let level_of = |test: &String| files.iter().find(|f| f.path == *test).and_then(|f| f.level.clone());
        let reaches = self.reaches.iter().map(|(file, tests)| {
            let tests = tests.iter().map(|t| (t.clone(), level_of(t))).collect();
            (file.clone(), Reach { tests, notes: self.notes.clone(), ..Reach::default() })
        }).collect();
        let ting = ting_fake::Fake { files: files.clone(), reaches, passages: BTreeMap::new() };
        let repo = repo_fake::Fake(
            Default::default(), FileStates(self.states.clone()), [("HEAD".to_string(), FileStates(self.base.clone()))].into(),
        );
        let results = self.outcomes.iter().map(|(test, outcome)| {
            let file = test.trim_start_matches("py:").split("::").next().unwrap();
            let zone_source = format!("{}/src.py", file.split('/').next().unwrap());
            let rows = [file.to_string(), zone_source].iter().map(|f| Row::new(WT, f.as_str(), self.state(f))).collect();
            let run = TestRun { leftovers: vec![], input_gap: 0, outcome: outcome.clone(), why: String::new(), output: String::new(),
                duration_ms: 5, rows, group: None };
            (test.clone(), Ok::<TestRun, RunError>(run))
        }).collect();
        let runners = Fakes(runner_fake::Fake { results, ..Default::default() });
        let rows = States(self.states.clone(), PathBuf::from("/repo"));
        let world = World {
            top: Path::new("/repo"), config: &config, store: &self.store, ting: &ting, repo: &repo, runners: &runners,
            rows: &rows, platform: "test", ready: &|| true,
        };
        let ask = Ask { level: level.into(), zone: zone.map(String::from), base: "HEAD".into(), plan, full, because: "asked".into() };
        let mut report = Report::default();
        let proved = prove(&world, &ask, &mut report);
        (report, proved)
    }

    fn state(&self, file: &str) -> String {
        self.states.get(file).cloned().unwrap_or_else(|| "-".into())
    }
}

/// The ids of the tests that ran.
pub fn ran(report: &Report) -> Vec<String> {
    report.ran.iter().map(|r| r.case.id.clone()).collect()
}

struct Fakes(runner_fake::Fake);

impl Runners for Fakes {
    fn runner(&self, _: &str) -> &dyn Runner {
        &self.0
    }
}

/// Every worktree row's state is the repository's.
struct States(BTreeMap<String, String>, PathBuf);

impl RowSource for States {
    fn top(&self) -> &Path {
        &self.1
    }
    fn private(&self, _: &Path) -> bool {
        false
    }
    fn declared_outside(&self, _: &Path) -> bool {
        false
    }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, self.0.get(name).cloned().unwrap_or_else(|| "-".into()))
    }
    fn current(&self, row: &Row) -> String {
        self.now(&row.kind, &row.name).hash
    }
    fn list_rows(&self, _: &str) -> Vec<Row> {
        Vec::new()
    }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>)
        -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> {
        None
    }
}
