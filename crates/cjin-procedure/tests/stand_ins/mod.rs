// codechi:test rit
//! A small repository behind the stand-ins: zones `a` and `b`, a file in no zone, tests at three levels.
mod refusing;
mod question;
pub use question::Question;
use cjin_cases::{JinConfig, RunnerConfig, TestCase, ZoneConfig};
use cjin_procedure::{prove, Ask, Proved, Runners, World};
use cjin_repo::{FileStates, Files, Repository};
use cjin_report::Report;
use cjin_rows::{ReadRows, Row, RowSource, LIST, OUT, STAT, WT};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use cjin_ting::{Note, Reach, TestFile};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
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
    /// Test files Ting lists with no declaration, and with a declared word of their own.
    pub undeclared: Vec<String>,
    pub declared: Vec<(String, String)>,
    pub reaches: BTreeMap<String, Vec<String>>,
    pub notes: Vec<Note>,
    pub ting_fails: Option<(Question, cjin_ting::TingError)>,
    blobs: BTreeMap<String, Vec<u8>>,
    pub stale: Vec<String>,
    pub outcomes: BTreeMap<String, String>,
    /// Besides its own file, the files each test reads; a test not named reads its zone's `src.py`.
    pub reads: BTreeMap<String, Vec<String>>,
    /// Tests the runner lists but gives no result for.
    pub silent: Vec<String>,
    /// The file of each cargo-style test (`rs:`), written inside product code.
    pub inline: BTreeMap<String, String>,
    /// Test files Ting reaches only through uncertain edges.
    pub uncertain: Vec<String>,
    /// Runner roots (`runner:root`) whose listing fails, naming no test.
    pub failing: Vec<String>,
    /// Runner roots (`runner:root`) whose listing fails for good, as a build that does not compile does.
    pub broken: Vec<String>,
    /// Files outside the worktree (absolute paths), each declared `outside`, with their states.
    pub outside: BTreeMap<String, String>,
    /// Whether the store refuses every receipt.
    pub refuse: bool,
    /// Files a sparse checkout leaves out: their index entry is in `states`, the disk has nothing.
    pub sparse: Vec<String>,
    /// Zones besides `a` and `b`, each with its declared paths.
    pub zones: Vec<(String, Vec<String>)>,
    /// The pytest runner's roots, as `jin.toml` writes them (`a`, `b` and `top` unless set), and the cargo runner's
    /// (`a` unless set).
    pub roots: Vec<String>,
    pub cargo_roots: Vec<String>,
    /// The swift runner's (`sw`) roots: no swift runner unless set.
    pub swift_roots: Vec<String>,
    /// How many file runs a proof may start before `ready` says no time is left (no bound when None), and the file
    /// runs at once.
    pub budget: Option<usize>,
    pub jobs: usize,
    /// A test whose run kills the proof (its runner panics, as a killed process would end it).
    pub kill: Option<String>,
    /// The most file runs under way at once, across proofs.
    pub peak: std::sync::atomic::AtomicUsize,
    /// What each proof said before its report, in order, across proofs.
    pub said: Mutex<Vec<String>>,
    pub lists: BTreeMap<String, Vec<String>>,
    pub probes: BTreeMap<String, Vec<String>>,
    /// The files each test is built from, kept as its result's group, apart from what it reads.
    pub compiled: BTreeMap<String, Vec<String>>,
    /// The runner roots (`runner:root`) listed, in order, across proofs.
    pub listed: Mutex<Vec<String>>,
    /// Whether a listing records what it read (each listed test's file, at its state now, and its folder's list of
    /// names, which never changes here), so a stored listing is current while those files are unchanged; without, no
    /// stored listing is ever current.
    pub listing_rows: bool,
    /// The `jobs` each preparation was given, across proofs.
    pub prepared: Mutex<Vec<usize>>,
    pub store: Memory,
    /// The prefixes every stored-failure query was limited to, across proofs.
    pub asked: Mutex<Vec<String>>,
    pub holders: BTreeMap<String, String>,
}

impl Repo {
    fn declare_by_blob(&mut self) {
        for (n, (file, level)) in TESTS.into_iter().enumerate() {
            let blob = format!("ab{n:038x}");
            self.states.insert(file.into(), blob.clone());
            self.base.insert(file.into(), blob.clone());
            self.blobs.insert(blob, format!("# codechi:test {level}\npass\n").into_bytes());
        }
    }

    pub fn new() -> Repo {
        let states: BTreeMap<String, String> =
            ["a/src.py", "b/src.py", "Makefile"].iter().map(|f| (f.to_string(), "1".to_string())).collect();
        let reaches = [
            ("a/src.py".to_string(), vec!["a/test_one.py".to_string(), "a/test_two.py".into(), "top/test_all.py".into()]),
            ("b/src.py".to_string(), vec!["b/test_b.py".to_string(), "top/test_all.py".into()]),
        ].into();
        let outcomes = TESTS.iter().map(|(f, _)| (id(f), "pass".to_string())).collect();
        let mut repo = Repo {
            ting_fails: None, blobs: BTreeMap::new(),
            base: states.clone(), states, undeclared: Vec::new(), declared: Vec::new(), reaches, notes: Vec::new(), stale: Vec::new(), outcomes,
            reads: BTreeMap::new(), silent: Vec::new(), inline: BTreeMap::new(), uncertain: Vec::new(), failing: Vec::new(), broken: Vec::new(),
            outside: BTreeMap::new(), refuse: false, sparse: Vec::new(), zones: Vec::new(), listed: Mutex::default(),
            roots: ["a", "b", "top"].map(String::from).to_vec(), cargo_roots: vec!["a".into()], swift_roots: Vec::new(), probes: BTreeMap::new(), compiled: BTreeMap::new(),
            budget: None, jobs: 1, said: Mutex::default(), kill: None, peak: Default::default(), listing_rows: false, prepared: Mutex::default(),
            lists: BTreeMap::new(),
            store: Memory::default(),
            asked: Mutex::default(),
            holders: BTreeMap::new(),
        };
        repo.declare_by_blob();
        repo
    }

    /// Edits `file` in the worktree.
    pub fn edit(&mut self, file: &str, state: &str) {
        self.states.insert(file.into(), state.into());
    }

    /// Proves at `level` with `--base HEAD`, and `zone`, `plan` and `full` as given.
    pub fn prove(&self, level: &str, zone: Option<&str>, plan: bool, full: bool) -> (Report, Result<Proved, String>) {
        self.with_world(|world| {
            let ask = Ask {
                level: level.into(), zone: zone.map(String::from), base: "HEAD".into(), plan, full, because: "asked".into(), jobs: self.jobs,
            };
            let mut report = Report::default();
            let proved = prove(world, &ask, &mut report);
            (report, proved)
        })
    }

    /// Asks `proven` at `level`, and `zone` as given.
    #[allow(dead_code)]
    pub fn proven(&self, level: &str, zone: Option<&str>) -> (Report, Result<(), String>) {
        self.with_world(|world| {
            let mut report = Report::default();
            let result = cjin_procedure::proven(world, level, zone, &mut report);
            (report, result)
        })
    }

    fn with_world<R>(&self, act: impl FnOnce(&World) -> R) -> R {
        let config = self.config();
        let mut files: Vec<TestFile> = TESTS.iter().map(|(f, l)| TestFile { path: f.to_string(), level: Some(l.to_string()) }).collect();
        files.extend(self.undeclared.iter().map(|f| TestFile { path: f.clone(), level: None }));
        files.extend(self.declared.iter().map(|(f, l)| TestFile { path: f.clone(), level: Some(l.clone()) }));
        let level_of = |test: &String| files.iter().find(|f| f.path == *test).and_then(|f| f.level.clone());
        let reaches = self.reaches.iter().map(|(file, tests)| {
            let tests: BTreeMap<String, Option<String>> = tests.iter().map(|t| (t.clone(), level_of(t))).collect();
            let uncertain = self.uncertain.iter().filter(|u| tests.contains_key(*u)).cloned().collect();
            (file.clone(), Reach { tests, uncertain, notes: self.notes.clone(), stale: self.stale.clone(), ..Reach::default() })
        }).collect();
        let ting = TestTing {
            inner: ting_fake::Fake { files, reaches, passages: BTreeMap::new(), declarations: BTreeMap::new() },
            fails: self.ting_fails.as_ref(),
        };
        let repo = SparseRepo {
            blobs: self.blobs.clone(),
            inner: repo_fake::Fake(
                Files { tracked: self.states.keys().cloned().collect(), ..Files::default() },
                FileStates(self.states.clone()), [("HEAD".to_string(), FileStates(self.base.clone()))].into(),
            ),
            sparse: self.sparse.iter().cloned().collect(),
        };
        let files: BTreeMap<String, Row> = if self.listing_rows {
            self.outcomes.keys().map(|test| {
                let file = self.inline.get(test).cloned().unwrap_or_else(|| test.trim_start_matches("py:").split("::").next().unwrap().to_string());
                (test.clone(), Row::new(WT, file.as_str(), self.state(&file)))
            }).collect()
        } else {
            BTreeMap::new()
        };
        let runners = Fakes {
            results: self.results(), inline: self.inline.clone(), failing: self.failing.clone(), broken: self.broken.clone(), listed: &self.listed,
            kill: self.kill.clone(), active: Default::default(), peak: &self.peak, started: Default::default(), files,
            parallel: self.jobs > 1, prepared: &self.prepared, holders: self.holders.clone(), sparse: self.sparse.iter().cloned().collect(),
        };
        let mut disk = self.states.clone();
        disk.retain(|file, _| !self.sparse.contains(file));
        let rows = States(disk, PathBuf::from("/repo"), self.outside.clone());
        let refusing = refusing::Refusing(&self.store, self.refuse, &self.asked);
        let store: &(dyn cjin_store::Store + Sync) = &refusing;
        let ready = |_: std::time::Duration| self.budget.is_none_or(|budget| runners.started.load(std::sync::atomic::Ordering::SeqCst) < budget);
        let world = World {
            top: Path::new("/repo"), config: &config, store, ting: &ting, repo: &repo, runners: &runners,
            rows: &rows, platform: "test", ready: &ready, fits: &ready, say: &|line: &str| self.said.lock().unwrap().push(line.to_string()),
        };
        act(&world)
    }

    /// `jin.toml`: levels zut, zit, rit; zones `a` and `b`; a pytest runner (`py`) over `a`, `b` and `top`, and a
    /// cargo runner (`rs`) over `a`.
    fn config(&self) -> JinConfig {
        let mut config = JinConfig {
            levels: ["zut", "zit", "rit"].map(String::from).to_vec(),
            zones: ["a", "b"].iter().map(|z| ZoneConfig { name: z.to_string(), paths: vec![z.to_string()] }).collect(),
            ..JinConfig::default()
        };
        config.zones.extend(self.zones.iter().map(|(name, paths)| ZoneConfig { name: name.clone(), paths: paths.clone() }));
        let roots = self.roots.iter().map(|r| r.as_str().into()).collect();
        config.runners.push(RunnerConfig { name: "py".into(), kind: "pytest".into(), roots, program: None });
        let cargo_roots = self.cargo_roots.iter().map(|r| r.as_str().into()).collect();
        config.runners.push(RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: cargo_roots, program: None });
        if !self.swift_roots.is_empty() {
            let roots = self.swift_roots.iter().map(|r| r.as_str().into()).collect();
            config.runners.push(RunnerConfig { name: "sw".into(), kind: "swift".into(), roots, program: None });
        }
        config
    }

    /// Each test's run: its outcome, and as its rows its own file and what it reads, at their states now.
    fn results(&self) -> BTreeMap<String, Result<TestRun, RunError>> {
        let mut results: BTreeMap<String, Result<TestRun, RunError>> = self.outcomes.iter().map(|(test, outcome)| {
            let file = self.inline.get(test).cloned().unwrap_or_else(|| test.trim_start_matches("py:").split("::").next().unwrap().to_string());
            let zone_source = format!("{}/src.py", file.split('/').next().unwrap());
            let read = self.reads.get(test).cloned().unwrap_or_else(|| vec![zone_source]);
            let mut rows: Vec<Row> = std::iter::once(&file).chain(&read).map(|f| match self.outside.get(f) {
                Some(state) => Row::new(OUT, f.as_str(), state.as_str()),
                None => Row::new(WT, f.as_str(), if self.sparse.contains(f) { "-".to_string() } else { self.state(f) }),
            }).collect();
            let present = |f: &String| if self.states.contains_key(f) && !self.sparse.contains(f) { "f" } else { "-" };
            rows.extend(self.probes.get(test).into_iter().flatten().map(|f| Row::new(STAT, f.as_str(), present(f))));
            rows.extend(self.lists.get(test).into_iter().flatten().map(|folder| Row::new(LIST, folder, "-")));
            let group = self.compiled.get(test).map(|files| {
                let members: Vec<Row> = files.iter().map(|f| match self.outside.get(f) {
                    Some(state) => Row::new(OUT, f.as_str(), state.as_str()),
                    None => Row::new(WT, f.as_str(), self.state(f)),
                }).collect();
                let row = cjin_rows::group_row(&format!("build:{test}"), &members);
                rows.push(row.clone());
                (format!("build:{test}"), row.hash, members)
            });
            let run = TestRun { leftovers: vec![], input_gap: 0, outcome: outcome.clone(), why: String::new(), output: String::new(),
                duration_ms: 5, rows, group };
            (test.clone(), Ok(run))
        }).collect();
        for test in &self.silent {
            results.insert(test.clone(), Err(RunError::unknown(test)));
        }
        results
    }

    fn state(&self, file: &str) -> String {
        self.states.get(file).cloned().unwrap_or_else(|| "-".into())
    }
}

struct TestTing<'a> {
    inner: ting_fake::Fake,
    fails: Option<&'a (Question, cjin_ting::TingError)>,
}

impl cjin_ting::Ting for TestTing<'_> {
    fn check_fresh(&self) -> Result<(), cjin_ting::TingError> {
        if let Some((Question::Fresh, error)) = self.fails {
            return Err(error.clone());
        }
        self.inner.check_fresh()
    }

    fn test_files(&self) -> Result<Vec<TestFile>, cjin_ting::TingError> {
        if let Some((Question::Files, error)) = self.fails {
            return Err(error.clone());
        }
        self.inner.test_files()
    }

    fn reach(&self, files: &[String]) -> Result<Reach, cjin_ting::TingError> {
        if let Some((Question::Reach(file), error)) = self.fails {
            if files.iter().any(|f| f == file) {
                return Err(error.clone());
            }
        }
        self.inner.reach(files)
    }

    fn passage(&self, test: &str, paths: &[String]) -> Result<cjin_ting::Passage, cjin_ting::TingError> {
        if let Some((Question::Passage, error)) = self.fails {
            return Err(error.clone());
        }
        self.inner.passage(test, paths)
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, cjin_ting::TingError> {
        self.inner.dependents(files, among)
    }

    fn declared(&self, name: &str) -> Result<Vec<cjin_ting::Declaration>, cjin_ting::TingError> {
        self.inner.declared(name)
    }

    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<cjin_ting::Declaration>>, cjin_ting::TingError> {
        self.inner.declared_all(names, under)
    }

    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, cjin_ting::TingError> {
        self.inner.mentioned_all(names, under)
    }
}

struct SparseRepo {
    blobs: BTreeMap<String, Vec<u8>>,
    inner: repo_fake::Fake,
    sparse: BTreeSet<String>,
}

impl Repository for SparseRepo {
    fn files(&self, top: &Path) -> Result<Files, String> {
        self.inner.files(top)
    }

    fn file_states(&self, top: &Path) -> Result<FileStates, String> {
        self.inner.file_states(top)
    }

    fn file_states_at(&self, top: &Path, rev: &str) -> Result<FileStates, String> {
        self.inner.file_states_at(top, rev)
    }

    fn blobs(&self, top: &Path, ids: &[String]) -> BTreeMap<String, Vec<u8>> {
        let mut blobs = self.inner.blobs(top, ids);
        blobs.extend(ids.iter().filter_map(|id| self.blobs.get(id).map(|bytes| (id.clone(), bytes.clone()))));
        blobs
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, String> {
        Ok(self.sparse.clone())
    }
}

/// The ids of the tests that ran.
#[allow(dead_code)]
pub fn ran(report: &Report) -> Vec<String> {
    report.ran.iter().map(|r| r.case.id.clone()).collect()
}

struct Fakes<'a> {
    parallel: bool,
    results: BTreeMap<String, Result<TestRun, RunError>>,
    inline: BTreeMap<String, String>,
    failing: Vec<String>,
    broken: Vec<String>,
    listed: &'a Mutex<Vec<String>>,
    kill: Option<String>,
    active: std::sync::atomic::AtomicUsize,
    peak: &'a std::sync::atomic::AtomicUsize,
    started: std::sync::atomic::AtomicUsize,
    files: BTreeMap<String, Row>,
    prepared: &'a Mutex<Vec<usize>>,
    holders: BTreeMap<String, String>,
    sparse: BTreeSet<String>,
}

impl Runners for Fakes<'_> {
    fn runner(&self, _: &str) -> &dyn Runner {
        self
    }

    fn prepare(&self, _: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, String> {
        self.prepared.lock().unwrap().push(jobs);
        Ok(BTreeSet::new())
    }
}

impl Runner for Fakes<'_> {
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.listed.lock().unwrap().push(format!("{}:{root}", runner.name));
        if self.failing.contains(&format!("{}:{root}", runner.name)) {
            return Err(ListingError::Pending { message: format!("{root} cannot be listed"), tracer_fault: false, tests: Vec::new() });
        }
        if self.broken.contains(&format!("{}:{root}", runner.name)) {
            return Err(ListingError::Fatal(format!("{root} does not compile")));
        }
        let tests: Vec<String> = self.results.keys().filter(|id| {
            let rest = id.strip_prefix(&format!("{}:", runner.name));
            rest.is_some_and(|rest| {
                let path = rest.split("::").next().unwrap_or(rest);
                let file = self.inline.get(*id).map_or(path, String::as_str);
                !self.sparse.contains(file) && (cjin_cases::path_within(root, path) || path.ends_with('/') && cjin_cases::path_within(path.trim_end_matches('/'), root))
            })
        }).cloned().collect();
        let mut rows: Vec<Row> = tests.iter().filter_map(|test| self.files.get(test).cloned()).collect();
        let folders: Vec<Row> = rows.iter().map(|row| Row::new(cjin_rows::LIST, row.name.rsplit_once('/').map_or(".", |(f, _)| f), "-")).collect();
        rows.extend(folders);
        rows.sort();
        rows.dedup();
        Ok(Discovery { ignored: Vec::new(), rows, tests })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        use std::sync::atomic::Ordering::SeqCst;
        if cases.iter().any(|case| self.kill.as_ref() == Some(&case.id)) {
            panic!("the proof was killed while {} ran", cases[0].id);
        }
        self.started.fetch_add(1, SeqCst);
        let now = self.active.fetch_add(1, SeqCst) + 1;
        self.peak.fetch_max(now, SeqCst);
        if self.parallel {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        self.active.fetch_sub(1, SeqCst);
        cases.iter().map(|case| self.results.get(&case.id).cloned().unwrap_or_else(|| Err(RunError::unknown(&case.id)))).collect()
    }

    fn file_of(&self, case: &TestCase) -> Result<String, String> {
        Ok(self.inline.get(&case.id).cloned().unwrap_or_else(|| case.file()))
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        self.holders.get(&case.id).cloned()
    }
}

/// Every worktree row's state is the repository's, an outside file's is its own, an existence row's `f` or `-`; a
/// declaration (`decl`) and a lock or toolchain file (`cjin_rows::settled`) never change.
struct States(BTreeMap<String, String>, PathBuf, BTreeMap<String, String>);

impl RowSource for States {
    fn top(&self) -> &Path {
        &self.1
    }
    fn private(&self, _: &Path) -> bool {
        false
    }
    fn declared_outside(&self, path: &Path) -> bool {
        self.2.contains_key(path.to_string_lossy().as_ref())
    }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        if kind == STAT {
            return Row::new(kind, name, if self.0.contains_key(name) { "f" } else { "-" });
        }
        Row::new(kind, name, self.0.get(name).or_else(|| self.2.get(name)).cloned().unwrap_or_else(|| "-".into()))
    }
    fn current(&self, row: &Row) -> String {
        if row.kind == cjin_rows::DECL || cjin_rows::settled(row) {
            return row.hash.clone();
        }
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
