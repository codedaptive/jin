// codechi:test rit
pub mod refusing;
pub mod counting;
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
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering, Ordering::Relaxed};
use std::time::{Duration, SystemTime};
use store_memory::Memory;

pub const TESTS: [(&str, &str); 5] = [
    ("a/test_one.py", "zut"), ("a/test_three.py", "zut"), ("a/test_two.py", "zit"), ("b/test_b.py", "zut"), ("top/test_all.py", "rit"),
];

pub fn id(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap().trim_end_matches(".py");
    format!("py:{file}::{name}")
}

pub struct Repo {
    top: PathBuf,
    pub texts: BTreeMap<String, String>,
    pub blobs: BTreeMap<String, String>,
    pub states: BTreeMap<String, String>,
    pub base: BTreeMap<String, String>,
    pub undeclared: Vec<String>,
    pub declared: Vec<(String, String)>,
    pub needs_features_folders: BTreeMap<String, String>,
    pub reaches: BTreeMap<String, Vec<String>>,
    pub passages: BTreeMap<(String, Vec<String>), cjin_ting::Passage>,
    pub notes: Vec<Note>,
    pub ting_forbidden: bool,
    pub placement_error: Option<cjin_ting::TingError>,
    pub ting_after_launch: Option<String>,
    pub ready_calls: AtomicUsize,
    pub later_calls: AtomicUsize,
    pub ting_fails: Option<(Question, cjin_ting::TingError)>,
    pub stale: Vec<String>,
    pub incomplete: bool,
    pub syncs: Option<cjin_ting::NotReady>,
    pub awaited: Mutex<Vec<std::time::Instant>>,
    pub ignored: Vec<String>,
    pub bounded: Vec<String>,
    pub include_ignored: bool,
    pub outcomes: BTreeMap<String, String>,
    pub pass_first: Vec<String>,
    pub runs_seen: Mutex<BTreeSet<String>>,
    pub reasons: BTreeMap<String, String>,
    pub outputs: BTreeMap<String, String>,
    pub reads: BTreeMap<String, Vec<String>>,
    pub silent: Vec<String>,
    pub errors: BTreeMap<String, RunError>,
    pub inline: BTreeMap<String, String>,
    pub uncertain: Vec<String>,
    pub failing: Vec<String>,
    pub failing_with: BTreeMap<String, String>,
    pub failing_traced: BTreeMap<String, String>,
    pub broken: Vec<String>,
    pub faulting: Vec<String>,
    pub faulting_once: bool,
    pub bound_at: Option<String>,
    pub stopping: Vec<String>,
    pub file_of_error: Option<String>,
    pub outside: BTreeMap<String, String>,
    pub caller_env: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub refuse: Option<String>,
    pub unreadable: Option<String>,
    pub newest_unusable: Vec<String>,
    pub unreadable_output: Option<String>,
    pub unusable: Option<String>,
    pub unusable_at: Option<(&'static str, String)>,
    pub save_fails: Option<String>,
    pub sparse: Vec<String>,
    pub ignored_files: Vec<String>,
    pub zones: Vec<(String, Vec<String>)>,
    pub roots: Vec<String>,
    pub cargo_roots: Vec<String>,
    pub swift_roots: Vec<String>,
    pub budget: Option<usize>,
    pub reads_window: refusing::ReadWindow,
    pub limits: Option<cjin_cases::Limits>,
    pub jobs: usize,
    pub kill: Option<String>,
    pub peak: std::sync::atomic::AtomicUsize,
    pub said: Mutex<Vec<String>>,
    pub lists: BTreeMap<String, Vec<String>>,
    pub built_lists: BTreeMap<String, Vec<String>>,
    pub probes: BTreeMap<String, Vec<String>>,
    pub compiled: BTreeMap<String, Vec<String>>,
    pub listed: Mutex<Vec<String>>,
    pub listing_rows: bool,
    pub prepared: Mutex<Vec<usize>>,
    pub store: Memory,
    pub requested_blobs: Mutex<Vec<String>>,
    pub asked: Mutex<Vec<String>>,
    pub holders: BTreeMap<String, String>,
    pub placed_on_listing: BTreeMap<String, String>,
    pub git_fails: BTreeMap<&'static str, String>,
    pub head: Option<String>,
    pub ancestors: BTreeSet<String>,
    pub clock_jump: Option<(String, Arc<AtomicU64>)>,
    pub current_rows: Mutex<Vec<Row>>,
    pub builds_from_calls: AtomicUsize,
    pub build_rows: Vec<Row>,
    pub build_rows_checked: AtomicUsize,
}

impl Repo {
    fn declare_by_blob(&mut self) {
        for (n, (file, level)) in TESTS.into_iter().enumerate() {
            let blob = format!("ab{n:038x}");
            self.states.insert(file.into(), blob.clone());
            self.base.insert(file.into(), blob.clone());
            self.blobs.insert(blob, format!("# codechi:test {level}\npass\n"));
        }
    }

    pub fn new() -> Repo {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let top = std::env::temp_dir().join(format!("cjin-procedure-{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed)));
        std::fs::create_dir(&top).unwrap();
        let states: BTreeMap<String, String> =
            ["a/src.py", "b/src.py", "Makefile"].iter().map(|f| (f.to_string(), "1".to_string())).collect();
        let reaches = [
            ("a/src.py".to_string(), vec!["a/test_one.py".to_string(), "a/test_two.py".into(), "top/test_all.py".into()]),
            ("b/src.py".to_string(), vec!["b/test_b.py".to_string(), "top/test_all.py".into()]),
        ].into();
        let outcomes = TESTS.iter().map(|(f, _)| (id(f), "pass".to_string())).collect();
        let mut repo = Repo {
            top, texts: BTreeMap::new(),
            ting_forbidden: false,
            placement_error: None,
            ting_after_launch: None,
            ready_calls: AtomicUsize::new(0),
            later_calls: AtomicUsize::new(0),
            ting_fails: None, blobs: BTreeMap::new(),
            ignored: Vec::new(), bounded: Vec::new(), include_ignored: false,
            base: states.clone(), states, undeclared: Vec::new(), declared: Vec::new(), needs_features_folders: BTreeMap::new(), reaches, passages: BTreeMap::new(), notes: Vec::new(), stale: Vec::new(), incomplete: false, syncs: None, awaited: Mutex::default(), outcomes,
            pass_first: Vec::new(), runs_seen: Mutex::default(),
            reasons: BTreeMap::new(), outputs: BTreeMap::new(), errors: BTreeMap::new(),
            reads: BTreeMap::new(), silent: Vec::new(), inline: BTreeMap::new(), uncertain: Vec::new(), failing: Vec::new(), failing_with: BTreeMap::new(), failing_traced: BTreeMap::new(), broken: Vec::new(), faulting: Vec::new(), stopping: Vec::new(),
            faulting_once: false, bound_at: None, file_of_error: None, outside: BTreeMap::new(), caller_env: Vec::new(), env: BTreeMap::new(), refuse: None, unreadable: None, unreadable_output: None, unusable: None, unusable_at: None, save_fails: None, sparse: Vec::new(), ignored_files: Vec::new(), zones: Vec::new(), listed: Mutex::default(),
            roots: ["a", "b", "top"].map(String::from).to_vec(), cargo_roots: vec!["a".into()], swift_roots: Vec::new(), probes: BTreeMap::new(), compiled: BTreeMap::new(),
            reads_window: Default::default(),
            budget: None, limits: None, jobs: 1, said: Mutex::default(), kill: None, peak: Default::default(), listing_rows: false, prepared: Mutex::default(),
            lists: BTreeMap::new(), built_lists: BTreeMap::new(),
            newest_unusable: Vec::new(),
            store: Memory::default(),
            requested_blobs: Mutex::default(),
            asked: Mutex::default(),
            holders: BTreeMap::new(),
            placed_on_listing: BTreeMap::new(),
            git_fails: BTreeMap::new(),
            head: Some("c1".into()),
            ancestors: BTreeSet::new(),
            clock_jump: None,
            current_rows: Mutex::default(),
            builds_from_calls: AtomicUsize::new(0),
            build_rows: Vec::new(),
            build_rows_checked: AtomicUsize::new(0),
        };
        repo.declare_by_blob();
        repo
    }

    #[allow(dead_code)]
    pub fn top(&self) -> &Path {
        &self.top
    }

    pub fn edit(&mut self, file: &str, state: &str) {
        self.states.insert(file.into(), state.into());
    }

    pub fn prove(&self, level: &str, zone: Option<&str>, plan: bool, full: bool) -> (Report, Result<Proved, String>) {
        self.with_world(|world| {
            let ask = Ask {
                include_ignored: self.include_ignored,
                level: level.into(), zone: zone.map(String::from), base: "HEAD".into(), plan, full, because: "asked".into(), jobs: self.jobs,
            };
            let mut report = Report::default();
            let proved = prove(world, &ask, &mut report);
            (report, proved)
        })
    }

    pub fn prove_on_clock(&self, clock: &AtomicU64) -> (Report, Result<Proved, String>) {
        self.with_world(|world| {
            let ask = Ask {
                include_ignored: self.include_ignored,
                level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
                plan: false, full: true, because: "asked".into(), jobs: self.jobs,
            };
            let mut report = Report::default();
            let result = cjin_procedure::prove_on_clock(world, &ask, &mut report, &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
            (report, result)
        })
    }

    #[allow(dead_code)]
    pub fn prove_picked_on_clock(&self, clock: &AtomicU64) -> (Report, Result<Proved, String>) {
        self.with_world(|world| {
            let ask = Ask {
                include_ignored: self.include_ignored,
                level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
                plan: false, full: false, because: "asked".into(), jobs: self.jobs,
            };
            let mut report = Report::default();
            let result = cjin_procedure::prove_on_clock(world, &ask, &mut report, &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
            (report, result)
        })
    }

    #[allow(dead_code)]
    pub fn proven(&self, level: &str, zone: Option<&str>) -> (Report, Result<(), String>) {
        self.with_world(|world| {
            let mut report = Report::default();
            let result = cjin_procedure::proven(world, level, zone, &mut report);
            (report, result)
        })
    }

    #[allow(dead_code)]
    pub fn proven_on_clock(&self, level: &str, zone: Option<&str>, clock: &AtomicU64) -> (Report, Result<(), String>) {
        self.with_world(|world| {
            let mut report = Report::default();
            let result = cjin_procedure::proven_on_clock(world, level, zone, &mut report, &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
            (report, result)
        })
    }

    #[allow(dead_code)]
    pub fn counted_prove(&self, level: &str, zone: Option<&str>, plan: bool) -> (Report, Result<Proved, String>, Vec<String>) {
        let store = counting::Counting::new(&self.store);
        let ask = Ask {
            include_ignored: self.include_ignored,
            level: level.into(), zone: zone.map(String::from), base: "HEAD".into(),
            plan, full: false, because: "asked".into(), jobs: self.jobs,
        };
        let mut report = Report::default();
        let result = self.with_store(&store, |world| prove(world, &ask, &mut report));
        (report, result, store.into_writes())
    }

    pub fn with_world<R>(&self, act: impl FnOnce(&World) -> R) -> R {
        let refusing = refusing::Refusing(&self.store, &self.refuse, &self.asked, &self.unreadable, &self.unusable, &self.unusable_at, &self.save_fails, Mutex::new(None), Mutex::new(false), &self.newest_unusable, &self.unreadable_output, &self.reads_window);
        self.with_store(&refusing, act)
    }

    fn with_store<R>(&self, store: &(dyn cjin_store::Store + Sync), act: impl FnOnce(&World) -> R) -> R {
        let config = self.config();
        let mut files: Vec<TestFile> = TESTS.iter().map(|(f, l)| TestFile { path: f.to_string(), level: Some(l.to_string()) }).collect();
        files.extend(self.undeclared.iter().map(|f| TestFile { path: f.clone(), level: None }));
        files.extend(self.declared.iter().map(|(f, l)| TestFile { path: f.clone(), level: Some(l.clone()) }));
        for (name, text) in self.texts.iter().filter(|(name, _)| !files.iter().any(|file| file.path == **name)) {
            let path = self.top.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        for file in &files {
            if self.blobs.contains_key(self.state(&file.path).as_str()) {
                continue;
            }
            let path = self.top.join(&file.path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let text = self.texts.get(&file.path).cloned().unwrap_or_else(|| match &file.level {
                Some(level) => format!("{}\n", cjin_procedure::declaration_line(&file.path, level).unwrap()),
                None => "plain body\n".into(),
            });
            std::fs::write(path, text).unwrap();
        }
        let level_of = |test: &String| files.iter().find(|f| f.path == *test).and_then(|f| f.level.clone());
        let reaches = self.reaches.iter().map(|(file, tests)| {
            let tests: BTreeMap<String, Option<String>> = tests.iter().map(|t| (t.clone(), level_of(t))).collect();
            let uncertain = self.uncertain.iter().filter(|u| tests.contains_key(*u)).cloned().collect();
            (file.clone(), Reach { tests, uncertain, notes: self.notes.clone(), stale: self.stale.clone(), complete: !self.incomplete, ..Reach::default() })
        }).collect();
        let ting = TestTing {
            inner: ting_fake::Fake { files, reaches, passages: self.passages.clone(), declarations: BTreeMap::new() },
            forbidden: self.ting_forbidden,
            ready_calls: &self.ready_calls,
            later_calls: &self.later_calls,
            fails: self.ting_fails.as_ref(),
            syncs: self.syncs.as_ref(),
            awaited: &self.awaited,
        };
        let mut seen = self.states.clone();
        seen.retain(|file, _| !self.ignored_files.contains(file));
        let repo = SparseRepo {
            requested_blobs: &self.requested_blobs,
            inner: repo_fake::Fake(
                Files { tracked: seen.keys().cloned().collect(), ..Files::default() },
                FileStates(seen), [("HEAD".to_string(), FileStates(self.base.clone()))].into(),
            ),
            sparse: self.sparse.iter().cloned().collect(),
            blobs: self.blobs.clone(),
            fails: self.git_fails.clone(),
            head: self.head.clone(),
            ancestors: self.ancestors.clone(),
        };
        let files: BTreeMap<String, Row> = if self.listing_rows {
            self.outcomes.keys().map(|test| {
                let file = self.inline.get(test).cloned().unwrap_or_else(|| test.trim_start_matches("py:").split("::").next().unwrap().to_string());
                (test.clone(), Row::new(WT, file.as_str(), self.state(&file)))
            }).collect()
        } else {
            BTreeMap::new()
        };
        let mut disk = self.states.clone();
        disk.retain(|file, _| !self.sparse.contains(file));
        let rows = States(disk, self.top.clone(), self.outside.clone(), self.clock_jump.clone(), &self.current_rows, self.env.clone(), &self.build_rows_checked);
        let runners = Fakes {
            builds_from_calls: &self.builds_from_calls, build_rows: &self.build_rows, rows: &rows,
            placement_error: self.placement_error.clone(),
            ting_after_launch: self.ting_after_launch.as_deref(),
            ignored: &self.ignored, bounded: &self.bounded, needs_features_folders: self.needs_features_folders.clone(),
            pass_first: &self.pass_first, runs_seen: &self.runs_seen,
            results: self.results(), inline: self.inline.clone(), failing: self.failing.clone(), failing_with: self.failing_with.clone(), failing_traced: self.failing_traced.clone(), broken: self.broken.clone(), faulting: self.faulting.clone(), stopping: self.stopping.clone(), file_of_error: self.file_of_error.clone(), listed: &self.listed,
            kill: self.kill.clone(), active: Default::default(), peak: &self.peak, started: Default::default(), files,
            parallel: self.jobs > 1, prepared: &self.prepared, holders: self.holders.clone(), sparse: self.sparse.iter().cloned().collect(),
            compiled: self.compiled.clone(), bound_at: self.bound_at.clone(), faulting_once: self.faulting_once,
            reads_window: &self.reads_window,
            placed_on_listing: self.placed_on_listing.clone(), listed_before: self.listed.lock().unwrap().len(),
        };
        let ready = |_: std::time::Duration| self.budget.is_none_or(|budget| runners.started.load(std::sync::atomic::Ordering::SeqCst) < budget);
        let world = World {
            top: &self.top, config: &config, store, ting: &ting, repo: &repo, runners: &runners,
            rows: &rows, platform: "test", ready: &ready, fits: &ready, say: &|line: &str| self.said.lock().unwrap().push(line.to_string()),
        };
        act(&world)
    }

    fn config(&self) -> JinConfig {
        let mut config = JinConfig {
            levels: ["zut", "zit", "rit"].map(String::from).to_vec(),
            caller_env: self.caller_env.clone(),
            zones: ["a", "b"].iter().map(|z| ZoneConfig { name: z.to_string(), paths: vec![z.to_string()] }).collect(),
            limits: self.limits.unwrap_or_default(),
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

    fn results(&self) -> BTreeMap<String, Result<TestRun, RunError>> {
        let mut results: BTreeMap<String, Result<TestRun, RunError>> = self.outcomes.iter().map(|(test, outcome)| {
            let file = self.inline.get(test).cloned().unwrap_or_else(|| test.trim_start_matches("py:").split("::").next().unwrap().to_string());
            let zone_source = format!("{}/src.py", file.split('/').next().unwrap());
            let read = self.reads.get(test).cloned().unwrap_or_else(|| vec![zone_source]);
            let mut rows: Vec<Row> = std::iter::once(&file).chain(&read).map(|f| match self.outside.get(f) {
                Some(state) => Row::new(OUT, f.as_str(), state.as_str()),
                None => Row::new(WT, f.as_str(), if self.sparse.contains(f) { "-".to_string() } else { self.state(f) }),
            }).collect();
            rows.extend(self.caller_env.iter().map(|name| Row::new(cjin_rows::ENV, name, self.env.get(name).map_or("unset", String::as_str))));
            let present = |f: &String| if self.states.contains_key(f) && !self.sparse.contains(f) { "f" } else { "-" };
            rows.extend(self.probes.get(test).into_iter().flatten().map(|f| Row::new(STAT, f.as_str(), present(f))));
            rows.extend(self.lists.get(test).into_iter().flatten().map(|folder| Row::new(LIST, folder, self.state(folder))));
            let group = (self.compiled.contains_key(test) || self.built_lists.contains_key(test)).then(|| {
                let mut members: Vec<Row> = self.compiled.get(test).into_iter().flatten().map(|f| match self.outside.get(f) {
                    Some(state) => Row::new(OUT, f.as_str(), state.as_str()),
                    None => Row::new(WT, f.as_str(), self.state(f)),
                }).collect();
                members.extend(self.built_lists.get(test).into_iter().flatten().map(|folder| Row::new(LIST, folder, self.state(folder))));
                let row = cjin_rows::group_row(&format!("build:{test}"), &members);
                rows.push(row.clone());
                (format!("build:{test}"), row.hash, members)
            });
            let run = TestRun { leftovers: vec![], input_gap: 0, outcome: outcome.clone(),
                why: self.reasons.get(test).cloned().unwrap_or_default(), output: self.outputs.get(test).cloned().unwrap_or_default(),
                duration_ms: 5, rows, group, reason: None, untracked: vec![] };
            (test.clone(), Ok(run))
        }).collect();
        for test in &self.silent {
            results.insert(test.clone(), Err(RunError::unknown(test)));
        }
        for (test, error) in &self.errors {
            results.insert(test.clone(), Err(error.clone()));
        }
        results
    }

    fn state(&self, file: &str) -> String {
        self.states.get(file).cloned().unwrap_or_else(|| "-".into())
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.top);
    }
}

struct TestTing<'a> {
    forbidden: bool,
    ready_calls: &'a AtomicUsize,
    later_calls: &'a AtomicUsize,
    inner: ting_fake::Fake,
    fails: Option<&'a (Question, cjin_ting::TingError)>,
    syncs: Option<&'a cjin_ting::NotReady>,
    awaited: &'a Mutex<Vec<std::time::Instant>>,
}

impl TestTing<'_> {
    fn later(&self) -> Result<(), cjin_ting::TingError> {
        assert!(!self.forbidden, "Ting was asked");
        self.later_calls.fetch_add(1, Relaxed);
        match self.fails {
            Some((Question::Every, error)) => Err(error.clone()),
            _ => Ok(()),
        }
    }
}

impl cjin_ting::Ting for TestTing<'_> {
    fn ready(&self) -> Result<(), cjin_ting::NotReady> {
        assert!(!self.forbidden, "Ting was asked");
        self.ready_calls.fetch_add(1, Relaxed);
        if let Some(stale) = self.syncs {
            return Err(stale.clone());
        }
        match self.fails {
            Some((Question::Fresh | Question::Every, cjin_ting::TingError::NotReady(reason))) => Err(reason.clone()),
            Some((Question::Fresh | Question::Every, error)) => Err(cjin_ting::NotReady::Failed(error.to_string())),
            _ => self.inner.ready(),
        }
    }

    fn await_ready(&self, until: std::time::Instant) -> Result<(), cjin_ting::NotReady> {
        self.awaited.lock().unwrap().push(until);
        if self.syncs.is_some() {
            assert!(!self.forbidden, "Ting was asked");
            self.ready_calls.fetch_add(1, Relaxed);
            return Ok(());
        }
        self.ready()
    }

    fn check_fresh(&self) -> Result<(), cjin_ting::TingError> {
        self.later()?;
        self.inner.check_fresh()
    }

    fn test_files(&self) -> Result<Vec<TestFile>, cjin_ting::TingError> {
        self.later()?;
        if let Some((Question::Files, error)) = self.fails {
            return Err(error.clone());
        }
        self.inner.test_files()
    }

    fn reach(&self, files: &[String]) -> Result<Reach, cjin_ting::TingError> {
        self.later()?;
        if let Some((Question::Reach(file), error)) = self.fails {
            if files.iter().any(|f| f == file) {
                return Err(error.clone());
            }
        }
        self.inner.reach(files)
    }

    fn passage(&self, test: &str, paths: &[String]) -> Result<cjin_ting::Passage, cjin_ting::TingError> {
        self.later()?;
        if let Some((Question::Passage, error)) = self.fails {
            return Err(error.clone());
        }
        self.inner.passage(test, paths)
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, cjin_ting::TingError> {
        self.later()?;
        self.inner.dependents(files, among)
    }

    fn declared(&self, name: &str) -> Result<Vec<cjin_ting::Declaration>, cjin_ting::TingError> {
        self.later()?;
        self.inner.declared(name)
    }

    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<cjin_ting::Declaration>>, cjin_ting::TingError> {
        self.later()?;
        self.inner.declared_all(names, under)
    }

    fn mentioned_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<String>>, cjin_ting::TingError> {
        self.later()?;
        self.inner.mentioned_all(names, under)
    }
}

struct SparseRepo<'a> {
    requested_blobs: &'a Mutex<Vec<String>>,
    inner: repo_fake::Fake,
    sparse: BTreeSet<String>,
    blobs: BTreeMap<String, String>,
    fails: BTreeMap<&'static str, String>,
    head: Option<String>,
    ancestors: BTreeSet<String>,
}

impl SparseRepo<'_> {
    fn fail(&self, read: &str) -> Result<(), String> {
        self.fails.get(read).map_or(Ok(()), |error| Err(error.clone()))
    }
}

impl Repository for SparseRepo<'_> {
    fn live_set(&self, top: &Path) -> Result<Option<cjin_repo::LiveSet>, String> {
        Ok(Some(cjin_repo::LiveSet { folders: [top.to_path_buf()].into(), commits: BTreeSet::new() }))
    }

    fn head(&self, _: &Path) -> Result<Option<String>, String> {
        self.fail("head")?;
        Ok(self.head.clone())
    }

    fn is_ancestor(&self, _: &Path, commit: &str) -> Result<bool, String> {
        self.fail("is_ancestor")?;
        Ok(self.head.as_deref() == Some(commit) || self.ancestors.contains(commit))
    }

    fn files(&self, top: &Path) -> Result<Files, String> {
        self.fail("files")?;
        self.inner.files(top)
    }

    fn file_states(&self, top: &Path) -> Result<FileStates, String> {
        self.fail("file_states")?;
        self.inner.file_states(top)
    }

    fn file_states_at(&self, top: &Path, rev: &str) -> Result<FileStates, String> {
        self.fail("file_states_at")?;
        self.inner.file_states_at(top, rev)
    }

    fn blobs(&self, top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        self.fail("blobs")?;
        self.requested_blobs.lock().unwrap().extend_from_slice(ids);
        let missing: Vec<String> = ids.iter().filter(|id| !self.blobs.contains_key(*id)).cloned().collect();
        let mut blobs = self.inner.blobs(top, &missing)?;
        blobs.extend(ids.iter().filter_map(|id| self.blobs.get(id).map(|bytes| (id.clone(), bytes.as_bytes().to_vec()))));
        Ok(blobs)
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, String> {
        self.fail("left_out_files")?;
        Ok(self.sparse.clone())
    }
}

#[allow(dead_code)]
pub fn ran(report: &Report) -> Vec<String> {
    report.ran.iter().map(|r| r.case.id.clone()).collect()
}

struct Fakes<'a> {
    builds_from_calls: &'a AtomicUsize,
    build_rows: &'a [Row],
    rows: &'a States<'a>,
    placement_error: Option<cjin_ting::TingError>,
    ting_after_launch: Option<&'a str>,
    ignored: &'a [String],
    bounded: &'a [String],
    needs_features_folders: BTreeMap<String, String>,
    pass_first: &'a [String],
    runs_seen: &'a Mutex<BTreeSet<String>>,
    parallel: bool,
    results: BTreeMap<String, Result<TestRun, RunError>>,
    inline: BTreeMap<String, String>,
    failing: Vec<String>,
    failing_with: BTreeMap<String, String>,
    failing_traced: BTreeMap<String, String>,
    broken: Vec<String>,
    faulting: Vec<String>,
    faulting_once: bool,
    reads_window: &'a refusing::ReadWindow,
    bound_at: Option<String>,
    stopping: Vec<String>,
    file_of_error: Option<String>,
    listed: &'a Mutex<Vec<String>>,
    kill: Option<String>,
    active: std::sync::atomic::AtomicUsize,
    peak: &'a std::sync::atomic::AtomicUsize,
    started: std::sync::atomic::AtomicUsize,
    files: BTreeMap<String, Row>,
    prepared: &'a Mutex<Vec<usize>>,
    holders: BTreeMap<String, String>,
    placed_on_listing: BTreeMap<String, String>,
    listed_before: usize,
    sparse: BTreeSet<String>,
    compiled: BTreeMap<String, Vec<String>>,
}

impl Runners for Fakes<'_> {
    fn runner(&self, _: &str) -> &dyn Runner {
        self
    }

    fn prepare(&self, _: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, String> {
        self.prepared.lock().unwrap().push(jobs);
        if self.stopping.iter().any(|stop| stop == "prepare") {
            return Err(cjin_runner::told_to_stop("the build"));
        }
        Ok(BTreeSet::new())
    }
}

impl Runner for Fakes<'_> {
    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> {
        assert_eq!(self.started.load(std::sync::atomic::Ordering::SeqCst), 0);
        self.placement_error.clone()
    }

    fn list(&self, call: &cjin_runner::ListingCall) -> Result<Discovery, ListingError> {
        let (runner, root) = (call.runner, call.root);
        if self.bound_at.as_ref() == Some(&format!("{}:{root}", runner.name)) {
            cjin_runner::bound_invocation(std::time::Instant::now());
        }
        self.listed.lock().unwrap().push(format!("{}:{root}", runner.name));
        for (failures, tracer_fault) in [(&self.failing_with, false), (&self.failing_traced, true)] {
            if let Some(message) = failures.get(&format!("{}:{root}", runner.name)) {
                return Err(ListingError::Pending { message: message.clone(), tracer_fault, tests: Vec::new() });
            }
        }
        if self.failing.contains(&format!("{}:{root}", runner.name)) {
            return Err(ListingError::Pending { message: format!("{root} cannot be listed"), tracer_fault: false, tests: Vec::new() });
        }
        if self.broken.contains(&format!("1:{}:{root}", runner.name)) {
            return Err(ListingError::Fatal(format!("1:{root} does not compile")));
        }
        if self.broken.contains(&format!("{}:{root}", runner.name)) {
            return Err(ListingError::Fatal(format!("{root} does not compile")));
        }
        if self.faulting.contains(&format!("{}:{root}", runner.name))
            && (!self.faulting_once || self.listed.lock().unwrap().iter().filter(|source| *source == &format!("{}:{root}", runner.name)).count() == 1) {
            self.reads_window.listed.store(true, Relaxed);
            return Err(ListingError::Fatal(format!("4:{root} listing was stopped at the 360 s deadline, with every process it started.\n\
                tool fault: listing-timeout; slower path: a longer [limits] build")));
        }
        if self.stopping.contains(&format!("{}:{root}", runner.name)) {
            return Err(ListingError::Pending {
                message: cjin_runner::told_to_stop(&format!("{root} listing")), tracer_fault: false, tests: Vec::new(),
            });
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
        let (ignored, tests) = tests.into_iter().partition(|id| self.ignored.contains(id));
        Ok(Discovery { ignored, rows, tests, needs_features: Vec::new(), needs_features_folders: self.needs_features_folders.clone() })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        use std::sync::atomic::Ordering::SeqCst;
        if cases.iter().any(|case| self.kill.as_ref() == Some(&case.id)) {
            panic!("the proof was killed while {} ran", cases[0].id);
        }
        self.started.fetch_add(1, SeqCst);
        if let Some(reason) = self.ting_after_launch {
            self.runs_seen.lock().unwrap().extend(cases.iter().map(|case| case.id.clone()));
            return Err(RunError::Fatal(format!("ting:{reason}")));
        }
        let now = self.active.fetch_add(1, SeqCst) + 1;
        self.peak.fetch_max(now, SeqCst);
        if self.parallel {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        self.active.fetch_sub(1, SeqCst);
        if cases.iter().any(|case| self.bounded.contains(&case.id)) {
            let kept = cases.iter().map(|case| {
                if self.bounded.contains(&case.id) { None } else { self.results.get(&case.id).cloned().and_then(Result::ok) }
            }).collect();
            return Err(RunError::Bounded { message: "test bound stopped the run".into(), kept });
        }
        cases.iter().map(|case| {
            let mut result = self.results.get(&case.id).cloned().unwrap_or_else(|| Err(RunError::unknown(&case.id)));
            if self.pass_first.contains(&case.id) && !self.runs_seen.lock().unwrap().insert(case.id.clone()) {
                if let Ok(run) = &mut result {
                    run.outcome = "fail".into();
                }
            }
            result
        }).collect()
    }

    fn stored_file_of(&self, _case: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn file_of(&self, case: &TestCase) -> Result<String, String> {
        if let Some(error) = &self.file_of_error {
            return Err(error.clone());
        }
        if let Some(file) = self.placed_on_listing.get(&case.id).filter(|_| self.listed.lock().unwrap().len() > self.listed_before) {
            return Ok(file.clone());
        }
        Ok(self.inline.get(&case.id).cloned().unwrap_or_else(|| case.file()))
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        self.holders.get(&case.id).cloned()
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.builds_from_calls.fetch_add(1, Relaxed);
        for row in self.build_rows {
            self.rows.current(row);
        }
        let target = case.id.split("::").next().unwrap_or(&case.id);
        let mut matching = self.compiled.iter().filter(|(id, _)| id.split("::").next() == Some(target)).peekable();
        matching.peek()?;
        Some(matching.any(|(_, files)| files.iter().any(|f| f == file)))
    }
}

struct States<'a>(BTreeMap<String, String>, PathBuf, BTreeMap<String, String>, Option<(String, Arc<AtomicU64>)>, &'a Mutex<Vec<Row>>, BTreeMap<String, String>, &'a AtomicUsize);

#[allow(dead_code)]
pub const BUILD_ROW: &str = "build-row/";

impl RowSource for States<'_> {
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
        if let Some((_, clock)) = self.3.as_ref().filter(|(file, _)| file == name) {
            clock.fetch_add(61, Ordering::SeqCst);
        }
        if kind == cjin_rows::ENV {
            return Row::new(kind, name, self.5.get(name).map_or("unset", String::as_str));
        }
        if kind == STAT {
            let folder = format!("{}/", name.trim_end_matches('/'));
            let stat = if self.0.contains_key(name) { "f" } else if self.0.keys().any(|f| f.starts_with(&folder)) { "d" } else { "-" };
            return Row::new(kind, name, stat);
        }
        Row::new(kind, name, self.0.get(name).or_else(|| self.2.get(name)).cloned().unwrap_or_else(|| "-".into()))
    }
    fn current(&self, row: &Row) -> String {
        if row.name.starts_with(BUILD_ROW) {
            self.6.fetch_add(1, Relaxed);
            return row.hash.clone();
        }
        self.4.lock().unwrap().push(row.clone());
        if row.kind == cjin_rows::DECL || cjin_rows::settled(row) {
            if let Some((_, clock)) = self.3.as_ref().filter(|(file, _)| file == &row.name) {
                clock.fetch_add(61, Ordering::SeqCst);
            }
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
