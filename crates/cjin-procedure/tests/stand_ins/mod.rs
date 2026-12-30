// codechi:test rit
pub mod counting;
pub mod refusing;
mod question;
pub use question::Question;
use cjin_cases::{JinConfig, RunnerConfig, TestCase, ZoneConfig};
use cjin_procedure::{prove, Ask, DefaultBase, Proved, Runners, World};
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_report::Report;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, LIST, OUT, STAT, WT};
use cjin_runner::{Allowance, Budget, Guard, Permit};
use cjin_runner::{Chain, Discovery, Ending, ListingError, RunError, RunFault, Runner, StopKind, TestRun, Uncollected};
use cjin_ting::{Note, Reach, TestFile};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering, Ordering::Relaxed};
use std::time::{Duration, SystemTime};
use store_memory::Memory;

pub const TESTS: [(&str, &str); 5] = [
    ("a/test_one.py", "zut"), ("a/test_three.py", "zut"), ("a/test_two.py", "zit"), ("b/test_b.py", "zut"), ("top/test_all.py", "rit"),
];

pub fn id(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap().trim_end_matches(".py");
    format!("py:{file}::{name}")
}

#[allow(dead_code)]
pub fn py_listing(files: &[&str]) -> (Vec<String>, Vec<(String, String)>) {
    files.iter().map(|&file| {
        let test = id(file);
        (test.clone(), (test, file.into()))
    }).unzip()
}

#[allow(dead_code)]
pub fn in_order(text: &str, parts: &[&str]) -> bool {
    let mut rest = text;
    parts.iter().all(|part| rest.split_once(part).map(|(_, after)| rest = after).is_some())
}

#[allow(dead_code)]
pub fn failed(result: Result<(), RunFault>) -> String {
    match result {
        Err(RunFault::Failed(text)) => text,
        other => panic!("not a failure: {other:?}"),
    }
}

pub fn ting_cut() -> cjin_ting::TingError {
    cjin_ting::TingError::NotReady(cjin_ting::NotReady::Stopped(cjin_ting::StopKind::Bound, "the wait for Ting was cut".into(), Some("index.state indexing".into())))
}

#[allow(dead_code)]
pub fn told_row_in_child(test: &str, row: &str) -> bool {
    if let Ok(selected) = std::env::var("CJIN_TOLD_ROW_CHILD") {
        return selected == row;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env("CJIN_TOLD_ROW_CHILD", row)
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{row}: {stdout}\n{}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("running 1 test") && stdout.contains("1 passed"), "{row}: {stdout}");
    false
}

#[derive(Default)]
pub struct ReadWindow {
    pub recovers: Option<bool>,
    pub prune_fails: Option<String>,
    pub hold_fails: Option<(String, String)>,
    pub usable_while_passed: bool,
    pub totals: Mutex<Vec<Duration>>,
    pub prunes: AtomicUsize,
    pub prune_attempts: AtomicUsize,
    pub opened: std::sync::atomic::AtomicBool,
    pub failure_seen: std::sync::atomic::AtomicBool,
    pub calls_before_failure: AtomicUsize,
    pub receipt_attempts: Mutex<Vec<(String, String)>>,
    pub refuse_receipt: Option<(String, String)>,
    pub fail_receipt_attempt: Option<usize>,
    pub stop_on_failure: bool,
    pub stop_at_ting_after_failure: Option<Duration>,
    pub bound_at_ting_after_failure: bool,
    pub ends_on_failure: Vec<&'static str>,
    pub bound_on_failure: Option<Arc<AtomicU64>>,
    pub stop_on_window: bool,
    pub unreadable_outputs: BTreeMap<String, String>,
    pub registration_reasons: BTreeMap<String, String>,
}

pub struct Repo {
    top: PathBuf,
    pub texts: BTreeMap<String, String>,
    pub blobs: BTreeMap<String, String>,
    pub states: BTreeMap<String, String>,
    pub base: BTreeMap<String, String>,
    pub revisions: BTreeMap<String, BTreeMap<String, String>>,
    pub undeclared: Vec<String>,
    pub declared: Vec<(String, String)>,
    pub reaches: BTreeMap<String, Vec<String>>,
    pub notes: Vec<Note>,
    pub ting_forbidden: bool,
    pub placement_error: Option<cjin_ting::TingError>,
    pub placement_errors: BTreeMap<String, cjin_ting::TingError>,
    pub stop_at_placement_told: bool,
    pub bound_at_placement: bool,
    pub bound_at_fresh: bool,
    pub bound_at_fresh_until: bool,
    pub bound_after_fresh_until: bool,
    pub bound_at_run_end: bool,
    pub bound_at_case_end: Option<String>,
    pub bound_on_left_out: Option<std::time::Instant>,
    pub ready_calls: AtomicUsize,
    pub later_calls: AtomicUsize,
    pub ting_fails: Option<(Question, cjin_ting::TingError)>,
    pub syncs: Option<cjin_ting::NotReady>,
    pub awaited: Mutex<Vec<std::time::Instant>>,
    pub awaited_left_out: Mutex<Vec<BTreeSet<String>>>,
    pub ting_after_launch: Option<String>,
    pub ting_questions_after_launch: AtomicUsize,
    pub incomplete_reach: bool,
    pub stale: Vec<String>,
    pub fresh_reach_limit: Option<usize>,
    pub fresh_reaches: AtomicUsize,
    pub fresh_again: bool,
    pub fresh_checks: Mutex<Vec<BTreeSet<String>>>,
    pub fresh_until: Mutex<Vec<std::time::Instant>>,
    pub fresh_error: Option<cjin_ting::TingError>,
    pub ignored: Vec<String>,
    pub bounded: Vec<String>,
    pub include_ignored: bool,
    pub outcomes: BTreeMap<String, String>,
    pub run_ms: BTreeMap<String, i64>,
    pub chains: BTreeMap<String, Chain>,
    pub reasons: BTreeMap<String, String>,
    pub outputs: BTreeMap<String, String>,
    pub reads: BTreeMap<String, Vec<String>>,
    pub untracked_reads: BTreeMap<String, Vec<String>>,
    pub silent: Vec<String>,
    pub errors: BTreeMap<String, RunError>,
    pub ting_once: Vec<String>,
    pub started_cases: Mutex<Vec<String>>,
    pub inline: BTreeMap<String, String>,
    pub uncertain: Vec<String>,
    pub failing: Vec<String>,
    pub seen_failing: Vec<String>,
    pub uncollected: Vec<(String, String, bool)>,
    pub uncollected_builds: BTreeMap<(String, String), cjin_runner::UncollectedBuild>,
    pub broken: Vec<String>,
    pub faulting: Vec<String>,
    pub untagged_faulting: Vec<String>,
    pub faulting_once: Vec<String>,
    pub bound_at: Option<String>,
    pub untraced_once: Vec<String>,
    pub stopping: Vec<String>,
    pub stop_on_listing: bool,
    pub other_ends_at_listing: Vec<&'static str>,
    pub bounded_listings: Vec<String>,
    pub file_of_faults: Arc<Mutex<VecDeque<RunFault>>>,
    pub file_of_error: Option<RunFault>,
    pub file_of_error_after_listing: Option<(String, String, RunFault)>,
    pub stop_at_file_of_error: bool,
    pub file_of_error_clock: Option<(Arc<AtomicU64>, u64)>,
    pub outside: BTreeMap<String, String>,
    pub undeclared_outside: BTreeSet<String>,
    pub caller_env: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub refuse: Option<String>,
    pub unreadable: Option<String>,
    pub damaged: Vec<(String, String)>,
    pub newest_unusable: Vec<String>,
    pub newest_unusable_with_rows: Vec<String>,
    pub unreadable_output: Option<String>,
    pub unusable: Option<String>,
    pub unusable_at: Option<(&'static str, String)>,
    pub save_fails: Option<String>,
    pub reads_window: ReadWindow,
    pub sparse: Vec<String>,
    pub ignored_files: Vec<String>,
    pub default_zones: Vec<String>,
    pub shared_zones: Vec<String>,
    pub zones: Vec<(String, Vec<String>)>,
    pub levels: Option<Vec<String>>,
    pub roots: Vec<String>,
    pub cargo_roots: Vec<String>,
    pub swift_roots: Vec<String>,
    pub budget: Option<usize>,
    pub time_left: Option<Duration>,
    pub limits: Option<cjin_cases::Limits>,
    pub jobs: usize,
    pub kill: Option<String>,
    pub peak: std::sync::atomic::AtomicUsize,
    pub said: Mutex<Vec<String>>,
    pub lists: BTreeMap<String, Vec<String>>,
    pub built_lists: BTreeMap<String, Vec<String>>,
    pub probes: BTreeMap<String, Vec<String>>,
    pub compiled: BTreeMap<String, Vec<String>>,
    pub answers: BTreeMap<(String, String), Option<bool>>,
    pub listed: Mutex<Vec<String>>,
    pub listing_rows: bool,
    pub evidence: RunEvidence,
    pub prepared: Mutex<Vec<usize>>,
    pub store: Memory,
    pub set_aside: Option<cjin_store::SetAside>,
    pub requested_blobs: Mutex<Vec<String>>,
    pub asked: Mutex<Vec<String>>,
    pub holders: BTreeMap<String, String>,
    pub holder_calls: AtomicUsize,
    pub placed_on_listing: BTreeMap<String, String>,
    pub omit_from_listing: Vec<String>,
    pub git_fails: BTreeMap<&'static str, RunFault>,
    pub stop_at_git: Option<&'static str>,
    pub other_ends_at_git: Vec<&'static str>,
    pub stop_at_await: bool,
    pub other_ends_at_await: Vec<&'static str>,
    pub git_reads: Mutex<Vec<&'static str>>,
    pub revisions_read: Mutex<Vec<String>>,
    pub git_reads_at_wait: Mutex<Vec<Vec<&'static str>>>,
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
            top, texts: BTreeMap::new(), chains: BTreeMap::new(),
            ting_forbidden: false,
            placement_error: None,
            placement_errors: BTreeMap::new(),
            stop_at_placement_told: false,
            bound_at_placement: false,
            bound_at_fresh: false,
            bound_at_fresh_until: false,
            bound_after_fresh_until: false,
            bound_at_run_end: false,
            bound_at_case_end: None,
            bound_on_left_out: None,
            ready_calls: AtomicUsize::new(0),
            later_calls: AtomicUsize::new(0),
            ting_fails: None, syncs: None, awaited: Mutex::default(), awaited_left_out: Mutex::default(), ting_after_launch: None, ting_questions_after_launch: AtomicUsize::new(0), incomplete_reach: false, blobs: BTreeMap::new(),
            ignored: Vec::new(), bounded: Vec::new(), include_ignored: false,
            base: states.clone(), revisions: BTreeMap::new(), states, undeclared: Vec::new(), declared: Vec::new(), reaches, notes: Vec::new(), stale: Vec::new(), outcomes,
            fresh_reach_limit: None, fresh_reaches: AtomicUsize::new(0), fresh_again: false, fresh_checks: Mutex::default(), fresh_until: Mutex::default(), fresh_error: None,
            run_ms: BTreeMap::new(), reasons: BTreeMap::new(), outputs: BTreeMap::new(), errors: BTreeMap::new(), ting_once: Vec::new(), started_cases: Mutex::default(),
            reads: BTreeMap::new(), untracked_reads: BTreeMap::new(), silent: Vec::new(), inline: BTreeMap::new(), uncertain: Vec::new(), failing: Vec::new(), seen_failing: Vec::new(), broken: Vec::new(), faulting: Vec::new(), untagged_faulting: Vec::new(), faulting_once: Vec::new(), untraced_once: Vec::new(), stopping: Vec::new(), stop_on_listing: false, other_ends_at_listing: Vec::new(), bounded_listings: Vec::new(),
            file_of_faults: Default::default(), file_of_error: None, file_of_error_after_listing: None, stop_at_file_of_error: false, file_of_error_clock: None, outside: BTreeMap::new(), caller_env: Vec::new(), env: BTreeMap::new(), refuse: None, unreadable: None, unreadable_output: None, unusable: None, unusable_at: None, save_fails: None, sparse: Vec::new(), ignored_files: Vec::new(), zones: Vec::new(), listed: Mutex::default(),
            undeclared_outside: BTreeSet::new(), bound_at: None,
            default_zones: ["a", "b"].map(String::from).to_vec(),
            shared_zones: Vec::new(),
            levels: None, roots: ["a", "b", "top"].map(String::from).to_vec(), cargo_roots: vec!["a".into()], swift_roots: Vec::new(), probes: BTreeMap::new(), compiled: BTreeMap::new(), answers: BTreeMap::new(),
            budget: None, time_left: None, limits: None, jobs: 1, said: Mutex::default(), kill: None, peak: Default::default(), listing_rows: false, prepared: Mutex::default(),
            lists: BTreeMap::new(), built_lists: BTreeMap::new(), evidence: RunEvidence::default(),
            damaged: Vec::new(),
            uncollected: Vec::new(),
            uncollected_builds: BTreeMap::new(),
            newest_unusable: Vec::new(),
            reads_window: ReadWindow::default(),
            newest_unusable_with_rows: Vec::new(),
            store: Memory::default(),
            set_aside: None,
            requested_blobs: Mutex::default(),
            asked: Mutex::default(),
            holders: BTreeMap::new(),
            holder_calls: AtomicUsize::new(0),
            placed_on_listing: BTreeMap::new(),
            omit_from_listing: Vec::new(),
            git_fails: BTreeMap::new(),
            stop_at_git: None,
            other_ends_at_git: Vec::new(),
            stop_at_await: false,
            other_ends_at_await: Vec::new(),
            git_reads: Mutex::default(),
            revisions_read: Mutex::default(),
            git_reads_at_wait: Mutex::default(),
            clock_jump: None,
            current_rows: Mutex::default(),
            builds_from_calls: AtomicUsize::new(0),
            build_rows: Vec::new(),
            build_rows_checked: AtomicUsize::new(0),
        };
        repo.declare_by_blob();
        repo.store = Memory::default().with_kinds(cjin_cases::runner_kinds(&repo.config().runners));
        repo
    }

    #[allow(dead_code)]
    pub fn top(&self) -> &Path {
        &self.top
    }

    #[allow(dead_code)]
    pub fn materialise(&self) {
        let mut files = self.base.clone();
        files.extend(self.states.clone());
        for (file, state) in &mut files {
            if let Some(text) = self.blobs.get(state) {
                *state = text.clone();
            }
            if self.sparse.contains(file) {
                continue;
            }
            let path = self.top.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, state).unwrap();
        }
        let declared = TESTS.into_iter().map(|(file, level)| (file.to_string(), Some(level.to_string())))
            .chain(self.declared.iter().map(|(file, level)| (file.clone(), Some(level.clone()))))
            .chain(self.undeclared.iter().map(|file| (file.clone(), None)));
        for (file, level) in declared {
            if files.contains_key(&file) || self.sparse.contains(&file) {
                continue;
            }
            let path = self.top.join(&file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, self.test_text(&file, level.as_deref())).unwrap();
        }
    }

    fn test_text(&self, file: &str, level: Option<&str>) -> String {
        self.texts.get(file).cloned().unwrap_or_else(|| match level {
            Some(level) => format!("{}\n", cjin_procedure::declaration_line(file, level).unwrap()),
            None => "plain body\n".into(),
        })
    }

    #[allow(dead_code)]
    pub fn edit(&mut self, file: &str, state: &str) {
        self.states.insert(file.into(), state.into());
    }

    #[allow(dead_code)]
    pub fn save_receipt_now(&self, receipt: &cjin_store::Receipt) -> String {
        use cjin_store::Receipts;
        let digest = cjin_rows::program_hash(cjin_cases::listing_settings(&self.config()).as_bytes());
        self.store.save_receipt_with_config(receipt, &cjin_store::CallerEnv::new(), &digest).unwrap()
    }

    #[allow(dead_code)]
    pub fn prove(&self, level: &str, zone: Option<&str>, plan: bool, full: bool) -> (Report, Result<(), RunFault>) {
        let (report, _, result) = self.prove_carried(level, zone, plan, full);
        (report, result)
    }

    #[allow(dead_code)]
    pub fn prove_carried(&self, level: &str, zone: Option<&str>, plan: bool, full: bool) -> (Report, Proved, Result<(), RunFault>) {
        let mut proved = Proved::default();
        let (report, result) = self.prove_with(&self.refusing(), &self.ask(level, zone, plan, full), &mut proved);
        (report, proved, result)
    }

    fn ask(&self, level: &str, zone: Option<&str>, plan: bool, full: bool) -> Ask {
        Ask {
            include_ignored: self.include_ignored,
            level: level.into(), zone: zone.map(String::from), base: "HEAD".into(), commit: "HEAD".into(),
            plan, full, because: "asked".into(), jobs: self.jobs, default_base: DefaultBase::None,
        }
    }

    fn prove_with(&self, store: &(dyn cjin_store::Store + Sync), ask: &Ask, proved: &mut Proved) -> (Report, Result<(), RunFault>) {
        let mut report = Report::default();
        let (carried, result) = self.with_store(store, None, |world| prove(world, &self.store, None, ask, &mut report));
        *proved = carried;
        (report, result)
    }

    #[allow(dead_code)]
    pub fn prove_on_clock(&self, clock: &AtomicU64) -> (Report, Result<(), RunFault>) {
        self.clocked_prove(clock, true)
    }

    #[allow(dead_code)]
    pub fn prove_picked_on_clock(&self, clock: &AtomicU64) -> (Report, Result<(), RunFault>) {
        self.clocked_prove(clock, false)
    }

    fn clocked_prove(&self, clock: &AtomicU64, full: bool) -> (Report, Result<(), RunFault>) {
        self.with_world(|world| {
            let ask = self.ask("zut", Some("a"), false, full);
            let mut report = Report::default();
            let (_, result) = cjin_procedure::prove_on_clock(world, &self.store, None, &ask, &mut report, &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
            (report, result)
        })
    }

    #[allow(dead_code)]
    pub fn proven(&self, level: &str, zone: Option<&str>) -> (Report, Result<(), RunFault>) {
        self.proven_with(&self.refusing(), level, zone)
    }

    #[allow(dead_code)]
    pub fn proven_with(&self, store: &(dyn cjin_store::Store + Sync), level: &str, zone: Option<&str>) -> (Report, Result<(), RunFault>) {
        let mut report = Report::default();
        let result = self.with_store(store, None, |world| cjin_procedure::proven(world, level, zone, Some("HEAD"), &mut report));
        (report, result)
    }

    #[allow(dead_code)]
    pub fn proven_on_clock(&self, level: &str, zone: Option<&str>, clock: &AtomicU64) -> (Report, Result<(), RunFault>) {
        self.with_world(|world| {
            let mut report = Report::default();
            let result = cjin_procedure::proven_on_clock(world, level, zone, Some("HEAD"), &mut report, std::time::Instant::now(), &|| Duration::from_secs(clock.load(Ordering::SeqCst)));
            (report, result)
        })
    }

    #[allow(dead_code)]
    pub fn counted_proven(&self, level: &str, zone: Option<&str>) -> (Report, Result<(), RunFault>, Vec<String>) {
        let store = counting::Counting::new(&self.store);
        let (report, result) = self.proven_with(&store, level, zone);
        (report, result, store.into_writes())
    }

    #[allow(dead_code)]
    pub fn counted_prove(&self, level: &str, zone: Option<&str>, plan: bool) -> (Report, Result<(), RunFault>, Vec<String>) {
        let store = counting::Counting::new(&self.store);
        let (report, result) = self.prove_with(&store, &self.ask(level, zone, plan, false), &mut Proved::default());
        (report, result, store.into_writes())
    }

    #[allow(dead_code)]
    pub fn prove_holds(&self, level: &str, zone: Option<&str>) -> (Report, Result<(), RunFault>, Vec<(Vec<String>, Vec<String>, Vec<(String, String)>)>) {
        let store = counting::Counting::new(&self.store);
        let (report, result) = self.prove_with(&store, &self.ask(level, zone, false, false), &mut Proved::default());
        (report, result, store.into_holds())
    }

    fn refusing(&self) -> refusing::Refusing<'_> {
        refusing::Refusing(&self.store, &self.refuse, &self.asked, &self.unreadable, &self.unusable, &self.unusable_at, &self.save_fails, Mutex::new(None), Mutex::new(false), &self.newest_unusable, &self.unreadable_output, &self.reads_window, &self.set_aside, &self.newest_unusable_with_rows, &self.damaged)
    }

    #[allow(dead_code)]
    pub fn with_world<R>(&self, act: impl FnOnce(&World) -> R) -> R {
        self.with_store(&self.refusing(), None, act)
    }

    #[allow(dead_code)]
    pub fn with_fits<R>(&self, fits: impl Fn(Duration) -> bool + Sync, act: impl FnOnce(&World) -> R) -> R {
        struct Fits<F>(F);
        impl<F: Fn(Duration) -> bool + Sync> Budget for Fits<F> {
            fn fits(&self, need: Duration) -> bool { (self.0)(need) }
            fn spend(&self) {}
        }
        self.with_store(&self.refusing(), Some(&Fits(fits)), act)
    }

    fn with_store<R>(&self, store: &(dyn cjin_store::Store + Sync), budget: Option<&dyn Budget>, act: impl FnOnce(&World) -> R) -> R {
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
            std::fs::write(path, self.test_text(&file.path, file.level.as_deref())).unwrap();
        }
        let level_of = |test: &String| files.iter().find(|f| f.path == *test).and_then(|f| f.level.clone());
        let reaches = self.reaches.iter().map(|(file, tests)| {
            let tests: BTreeMap<String, Option<String>> = tests.iter().map(|t| (t.clone(), level_of(t))).collect();
            let uncertain = self.uncertain.iter().filter(|u| tests.contains_key(*u)).cloned().collect();
            (file.clone(), Reach { tests, uncertain, notes: self.notes.clone(), stale: self.stale.clone(), ..Reach::default() })
        }).collect();
        let ting = TestTing {
            inner: ting_fake::Fake { files, reaches, passages: BTreeMap::new(), declarations: BTreeMap::new(), cut_short: BTreeMap::new() },
            forbidden: self.ting_forbidden,
            ready_calls: &self.ready_calls,
            later_calls: &self.later_calls,
            reads_window: &self.reads_window,
            fails: self.ting_fails.as_ref(),
            syncs: self.syncs.as_ref(),
            stop_at_await: self.stop_at_await,
            other_ends_at_await: &self.other_ends_at_await,
            awaited: &self.awaited,
            awaited_left_out: &self.awaited_left_out,
            git_reads: &self.git_reads,
            git_reads_at_wait: &self.git_reads_at_wait,
            after_launch: self.ting_after_launch.as_deref(), peak: &self.peak,
            questions_after_launch: &self.ting_questions_after_launch,
            incomplete_reach: self.incomplete_reach,
            fresh_reach_limit: self.fresh_reach_limit,
            fresh_reaches: &self.fresh_reaches,
            fresh_again: self.fresh_again,
            fresh_checks: &self.fresh_checks,
            fresh_until: &self.fresh_until,
            fresh_error: self.fresh_error.as_ref(),
            bound_at_fresh: self.bound_at_fresh,
            bound_at_fresh_until: self.bound_at_fresh_until,
            bound_after_fresh_until: self.bound_after_fresh_until,
        };
        let mut seen = self.states.clone();
        seen.retain(|file, _| !self.ignored_files.contains(file));
        let tracked: BTreeSet<String> = seen.keys().cloned().collect();
        let mut revisions: BTreeMap<String, FileStates> = self.revisions.iter()
            .map(|(revision, states)| (revision.clone(), FileStates(states.clone()))).collect();
        revisions.insert("HEAD".to_string(), FileStates(self.base.clone()));
        let repo = SparseRepo {
            bound_on_left_out: self.bound_on_left_out,
            git_reads: &self.git_reads,
            revisions_read: &self.revisions_read,
            requested_blobs: &self.requested_blobs,
            inner: repo_fake::Fake(
                Files { tracked: tracked.clone(), ..Files::default() },
                FileStates(seen), revisions.into(),
            ),
            sparse: self.sparse.iter().cloned().collect(),
            blobs: self.blobs.clone(),
            fails: self.git_fails.clone(),
            stop_at_git: self.stop_at_git,
            other_ends_at_git: &self.other_ends_at_git,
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
        let rows = States(
            disk, self.top.clone(), self.outside.clone(), self.clock_jump.clone(),
            &self.current_rows, self.env.clone(), &self.undeclared_outside, tracked, &self.build_rows_checked,
        );
        let checks = AtomicBool::new(false);
        let guard = Checks(&checks);
        let starts = Starts { budget: self.budget, time_left: self.time_left, spent: AtomicUsize::new(0) };
        let permit = Allowance::new(budget.unwrap_or(&starts), &guard);
        let runners = Fakes {
            permit: &permit,
            evidence: &self.evidence,
            builds_from_calls: &self.builds_from_calls, build_rows: &self.build_rows, rows: &rows,
            placement_error: self.placement_error.clone(),
            stop_at_placement_told: self.stop_at_placement_told,
            bound_at_placement: self.bound_at_placement,
            bound_at_run_end: self.bound_at_run_end,
            bound_at_case_end: self.bound_at_case_end.as_deref(),
            ignored: &self.ignored, bounded: &self.bounded,
            uncollected: self.uncollected.clone(),
            uncollected_builds: self.uncollected_builds.clone(),
            results: self.results(), inline: self.inline.clone(), failing: self.failing.clone(), seen_failing: self.seen_failing.clone(), broken: self.broken.clone(), faulting: self.faulting.clone(), untagged_faulting: self.untagged_faulting.clone(), faulting_once: self.faulting_once.clone(), untraced_once: self.untraced_once.clone(), stopping: self.stopping.clone(), bounded_listings: self.bounded_listings.clone(), file_of_faults: self.file_of_faults.clone(), file_of_error: self.file_of_error.clone(), file_of_error_after_listing: self.file_of_error_after_listing.clone(), stop_at_file_of_error: self.stop_at_file_of_error, file_of_error_clock: self.file_of_error_clock.clone(), listed: &self.listed,
            stop_on_listing: self.stop_on_listing, other_ends_at_listing: &self.other_ends_at_listing,
            kill: self.kill.clone(), active: Default::default(), peak: &self.peak, started: Default::default(), files, listing_states: &self.states,
            parallel: self.jobs > 1, prepared: &self.prepared, holders: self.holders.clone(), holder_calls: &self.holder_calls, sparse: self.sparse.iter().cloned().collect(),
            compiled: self.compiled.clone(), answers: self.answers.clone(), chains: self.chains.clone(), bound_at: self.bound_at.clone(),
            ting_once: self.ting_once.iter().cloned().collect(), ting_failed: Mutex::default(), started_cases: &self.started_cases,
            placed_on_listing: self.placed_on_listing.clone(), omit_from_listing: &self.omit_from_listing,
            listed_before: self.listed.lock().unwrap().len(),
        };
        let by_kind = self.placement_errors.iter().map(|(kind, error)| (kind.clone(), PlacementRunner {
            inner: &runners, error: error.clone(),
        })).collect();
        let selected = SelectedRunners { inner: &runners, by_kind };
        let world = World {
            top: &self.top, config: &config, store, ting: &ting, repo: &repo, runners: &selected,
            rows: &rows, platform: "test", permit: &permit, checks_passed: &checks,
            say: &|line: &str| self.said.lock().unwrap().push(line.to_string()),
        };
        act(&world)
    }

    fn config(&self) -> JinConfig {
        let mut config = JinConfig {
            levels: self.levels.clone().unwrap_or_else(|| ["zut", "zit", "rit"].map(String::from).to_vec()),
            caller_env: self.caller_env.clone(),
            zones: self.default_zones.iter().map(|z| ZoneConfig { name: z.clone(), paths: vec![z.clone()], shared: self.shared_zones.contains(z) }).collect(),
            limits: self.limits.unwrap_or_default(),
            ..JinConfig::default()
        };
        config.zones.extend(self.zones.iter().map(|(name, paths)| ZoneConfig { name: name.clone(), paths: paths.clone(), shared: self.shared_zones.contains(name) }));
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
            if let Some(Chain::Rows(chain)) = self.chains.get(test) {
                rows.extend(chain.iter().cloned());
            }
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
                duration_ms: Some(self.run_ms.get(test).copied().unwrap_or(5)), file_duration_ms: None, rows, group, reason: None, fault: None,
                untracked: self.untracked_reads.get(test).cloned().unwrap_or_default(),
                started: SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(), ended_at: SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(),
                evidence: self.evidence.clone(), build_records: Default::default() };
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
    reads_window: &'a ReadWindow,
    inner: ting_fake::Fake,
    fails: Option<&'a (Question, cjin_ting::TingError)>,
    syncs: Option<&'a cjin_ting::NotReady>,
    stop_at_await: bool,
    other_ends_at_await: &'a [&'static str],
    awaited: &'a Mutex<Vec<std::time::Instant>>,
    awaited_left_out: &'a Mutex<Vec<BTreeSet<String>>>,
    git_reads: &'a Mutex<Vec<&'static str>>,
    git_reads_at_wait: &'a Mutex<Vec<Vec<&'static str>>>,
    after_launch: Option<&'a str>,
    peak: &'a AtomicUsize,
    questions_after_launch: &'a AtomicUsize,
    incomplete_reach: bool,
    fresh_reach_limit: Option<usize>,
    fresh_reaches: &'a AtomicUsize,
    fresh_again: bool,
    fresh_checks: &'a Mutex<Vec<BTreeSet<String>>>,
    fresh_until: &'a Mutex<Vec<std::time::Instant>>,
    fresh_error: Option<&'a cjin_ting::TingError>,
    bound_at_fresh: bool,
    bound_at_fresh_until: bool,
    bound_after_fresh_until: bool,
}

fn note_ting_end(error: &cjin_ting::TingError) {
    if matches!(error, cjin_ting::TingError::Stopped(cjin_ting::StopKind::Told, _)
        | cjin_ting::TingError::NotReady(cjin_ting::NotReady::Stopped(cjin_ting::StopKind::Told, _, _))) {
        cjin_runner::note_run_end();
    }
}

impl TestTing<'_> {
    fn later(&self) -> Result<(), cjin_ting::TingError> {
        assert!(!self.forbidden, "Ting was asked");
        self.later_calls.fetch_add(1, Relaxed);
        if self.reads_window.bound_at_ting_after_failure && self.reads_window.failure_seen.load(Relaxed) {
            cjin_runner::bound_invocation(std::time::Instant::now());
            return Err(ting_cut());
        }
        if let Some(left) = self.reads_window.stop_at_ting_after_failure.filter(|_| self.reads_window.failure_seen.load(Relaxed)) {
            cjin_runner::bound_invocation(std::time::Instant::now() + left);
            cjin_runner::request_stop();
            return Err(cjin_ting::TingError::Stopped(cjin_ting::StopKind::Told, "Ting was told to stop".into()));
        }
        if self.peak.load(Relaxed) > 0 {
            self.questions_after_launch.fetch_add(1, Relaxed);
            if let Some(reason) = self.after_launch {
                return Err(cjin_ting::TingError::Other(reason.into()));
            }
        }
        match self.fails {
            Some((Question::Every, error)) => {
                note_ting_end(error);
                Err(error.clone())
            },
            _ => Ok(()),
        }
    }
}

impl cjin_ting::Ting for TestTing<'_> {
    fn ready(&self) -> Result<(), cjin_ting::NotReady> {
        assert!(!self.forbidden, "Ting was asked");
        self.ready_calls.fetch_add(1, Relaxed);
        if let Some(stale) = self.syncs {
            if matches!(stale, cjin_ting::NotReady::Stopped(cjin_ting::StopKind::Told, _, _)) {
                cjin_runner::note_run_end();
            }
            return Err(stale.clone());
        }
        match self.fails {
            Some((Question::Fresh | Question::Every, error @ cjin_ting::TingError::NotReady(reason))) => {
                note_ting_end(error);
                Err(reason.clone())
            },
            Some((Question::Fresh | Question::Every, error)) => {
                note_ting_end(error);
                Err(cjin_ting::NotReady::Failed(error.to_string()))
            },
            _ => self.inner.ready(),
        }
    }

    fn await_ready(&self, until: std::time::Instant, left_out: &BTreeSet<String>) -> Result<(), cjin_ting::NotReady> {
        self.git_reads_at_wait.lock().unwrap().push(self.git_reads.lock().unwrap().clone());
        self.awaited.lock().unwrap().push(until);
        self.awaited_left_out.lock().unwrap().push(left_out.clone());
        if self.stop_at_await {
            cjin_runner::request_stop();
            for _ in self.other_ends_at_await {
                cjin_runner::note_run_end();
            }
        }
        if cjin_runner::deadline().is_some_and(|end| end < until) {
            return Err(cjin_ting::NotReady::Stopped(cjin_ting::StopKind::Bound, "the wait for Ting was cut".into(), None));
        }
        if self.syncs.is_some() {
            assert!(!self.forbidden, "Ting was asked");
            self.ready_calls.fetch_add(1, Relaxed);
            return Ok(());
        }
        self.ready()
    }

    fn check_fresh(&self, until: std::time::Instant, left_out: &BTreeSet<String>) -> Result<(), cjin_ting::TingError> {
        self.later()?;
        self.fresh_checks.lock().unwrap().push(left_out.clone());
        self.fresh_until.lock().unwrap().push(until);
        if self.bound_at_fresh {
            cjin_runner::bound_invocation(std::time::Instant::now());
        }
        if self.bound_at_fresh_until {
            cjin_runner::bound_invocation(until);
        }
        if self.bound_after_fresh_until {
            cjin_runner::bound_invocation(until + std::time::Duration::from_millis(500));
        }
        if cjin_runner::deadline().is_some_and(|end| end < until) {
            return Err(ting_cut());
        }
        if self.fresh_again {
            self.fresh_reaches.store(0, Relaxed);
        }
        if let Some(error) = self.fresh_error {
            note_ting_end(error);
            return Err(error.clone());
        }
        self.inner.check_fresh(until, left_out)
    }

    fn test_files(&self, left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, cjin_ting::TingError> {
        self.later()?;
        if let Some((Question::Files, error)) = self.fails {
            note_ting_end(error);
            return Err(error.clone());
        }
        self.inner.test_files(left_out)
    }

    fn test_listing(&self, left_out: &BTreeSet<String>) -> Result<cjin_ting::TestListing, cjin_ting::TingError> {
        let files = self.test_files(left_out);
        if let Err(cjin_ting::TingError::NotReady(cjin_ting::NotReady::Stale(detail))) = &files {
            if let Some(stale) = cjin_ting::stale_names(detail) {
                return Ok(cjin_ting::TestListing { files: self.inner.test_files(left_out)?, stale });
            }
        }
        Ok(cjin_ting::TestListing { files: files?, stale: Vec::new() })
    }

    fn reach(&self, files: &[String]) -> Result<Reach, cjin_ting::TingError> {
        self.later()?;
        if let Some((Question::Reach(file), error)) = self.fails {
            if files.iter().any(|f| f == file) {
                note_ting_end(error);
                return Err(error.clone());
            }
        }
        let mut reach = self.inner.reach(files)?;
        let checks = self.fresh_checks.lock().unwrap().len();
        if checks > 0 && (self.fresh_again && checks >= 2
            || self.fresh_reach_limit.is_some_and(|limit| self.fresh_reaches.fetch_add(1, Relaxed) < limit))
        {
            reach.stale.clear();
        }
        if self.incomplete_reach { reach.complete = false; }
        Ok(reach)
    }

    fn passage(&self, test: &str, paths: &[String]) -> Result<cjin_ting::Passage, cjin_ting::TingError> {
        self.later()?;
        if let Some((Question::Passage, error)) = self.fails {
            note_ting_end(error);
            return Err(error.clone());
        }
        self.inner.passage(test, paths)
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, cjin_ting::TingError> {
        self.later()?;
        self.inner.dependents(files, among)
    }

    fn declared_all(&self, names: &[String], under: &str, end: std::time::Instant)
        -> Result<BTreeMap<String, Result<Vec<cjin_ting::Declaration>, cjin_ting::NotReady>>, cjin_ting::TingError> {
        self.later()?;
        self.inner.declared_all(names, under, end)
    }

    fn mentioned_all(&self, names: &[String], under: &str, end: std::time::Instant)
        -> Result<BTreeMap<String, Result<Vec<String>, cjin_ting::NotReady>>, cjin_ting::TingError> {
        self.later()?;
        self.inner.mentioned_all(names, under, end)
    }
}

struct SparseRepo<'a> {
    bound_on_left_out: Option<std::time::Instant>,
    git_reads: &'a Mutex<Vec<&'static str>>,
    revisions_read: &'a Mutex<Vec<String>>,
    requested_blobs: &'a Mutex<Vec<String>>,
    inner: repo_fake::Fake,
    sparse: BTreeSet<String>,
    blobs: BTreeMap<String, String>,
    fails: BTreeMap<&'static str, RunFault>,
    stop_at_git: Option<&'static str>,
    other_ends_at_git: &'a [&'static str],
}

impl SparseRepo<'_> {
    fn fail(&self, read: &'static str) -> Result<(), RunFault> {
        self.git_reads.lock().unwrap().push(read);
        if self.stop_at_git == Some(read) {
            if !cjin_runner::stop_requested() {
                cjin_runner::request_stop();
            }
            for _ in self.other_ends_at_git {
                cjin_runner::note_run_end();
            }
        }
        self.fails.get(read).map_or(Ok(()), |error| {
            if matches!(error, RunFault::Stopped(StopKind::Ended, _)) {
                cjin_runner::note_run_end();
            }
            Err(error.clone())
        })
    }
}

impl Repository for SparseRepo<'_> {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> {
        Ok(None)
    }

    fn files(&self, top: &Path) -> Result<Files, RunFault> {
        self.fail("files")?;
        self.inner.files(top)
    }

    fn file_states(&self, top: &Path) -> Result<FileStates, RunFault> {
        self.fail("file_states")?;
        self.inner.file_states(top)
    }

    fn file_states_at(&self, top: &Path, rev: &str) -> Result<FileStates, RunFault> {
        self.revisions_read.lock().unwrap().push(rev.to_string());
        self.fail("file_states_at")?;
        self.inner.file_states_at(top, rev)
    }

    fn commit_of(&self, top: &Path, rev: &str) -> CommitAnswer {
        self.inner.commit_of(top, rev)
    }

    fn blobs(&self, top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
        self.fail("blobs")?;
        self.requested_blobs.lock().unwrap().extend_from_slice(ids);
        let missing: Vec<String> = ids.iter().filter(|id| !self.blobs.contains_key(*id)).cloned().collect();
        let mut blobs = self.inner.blobs(top, &missing)?;
        blobs.extend(ids.iter().filter_map(|id| self.blobs.get(id).map(|bytes| (id.clone(), bytes.as_bytes().to_vec()))));
        Ok(blobs)
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, RunFault> {
        self.fail("left_out_files")?;
        if let Some(end) = self.bound_on_left_out {
            cjin_runner::bound_invocation(end);
        }
        Ok(self.sparse.clone())
    }
}

#[allow(dead_code)]
pub fn ran(report: &Report) -> Vec<String> {
    report.ran.iter().map(|r| r.case.id.clone()).collect()
}

struct PlacementRunner<'a> {
    inner: &'a Fakes<'a>,
    error: cjin_ting::TingError,
}

struct SelectedRunners<'a> {
    inner: &'a Fakes<'a>,
    by_kind: BTreeMap<String, PlacementRunner<'a>>,
}

impl Runners for SelectedRunners<'_> {
    fn runner(&self, kind: &str) -> &dyn Runner {
        self.by_kind.get(kind).map_or(self.inner as &dyn Runner, |runner| runner as &dyn Runner)
    }

    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, RunError> {
        self.inner.prepare(cases, jobs)
    }
}

impl Runner for PlacementRunner<'_> {
    fn chain(&self, case: &TestCase) -> Chain {
        self.inner.chain(case)
    }

    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> {
        None
    }

    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> {
        self.inner.check_placement();
        self.inner.note_placement_end(&self.error);
        Some(self.error.clone())
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.inner.list(runner, root)
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.inner.run_file(cases)
    }

    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.stored_file_of(case)
    }

    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> {
        self.inner.file_of(case)
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        self.inner.holder_of(case)
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.inner.builds_from(case, file)
    }

    fn uncollected_builds_from(&self, root: &str, source: &str, file: &str) -> cjin_runner::UncollectedBuild {
        self.inner.uncollected_builds_from(root, source, file)
    }
}

struct Checks<'a>(&'a AtomicBool);

impl Guard for Checks<'_> {
    fn passed(&self) -> bool { self.0.load(Ordering::SeqCst) }
}

struct Starts {
    budget: Option<usize>,
    time_left: Option<Duration>,
    spent: AtomicUsize,
}

impl Budget for Starts {
    fn fits(&self, need: Duration) -> bool {
        self.budget.is_none_or(|budget| self.spent.load(Ordering::SeqCst) < budget)
            && self.time_left.is_none_or(|left| need <= left)
    }

    fn spend(&self) {
        self.spent.fetch_add(1, Ordering::SeqCst);
    }
}

struct Fakes<'a> {
    permit: &'a dyn Permit,
    evidence: &'a RunEvidence,
    builds_from_calls: &'a AtomicUsize,
    build_rows: &'a [Row],
    rows: &'a States<'a>,
    placement_error: Option<cjin_ting::TingError>,
    stop_at_placement_told: bool,
    bound_at_placement: bool,
    bound_at_run_end: bool,
    bound_at_case_end: Option<&'a str>,
    ignored: &'a [String],
    bounded: &'a [String],
    parallel: bool,
    results: BTreeMap<String, Result<TestRun, RunError>>,
    chains: BTreeMap<String, Chain>,
    inline: BTreeMap<String, String>,
    failing: Vec<String>,
    seen_failing: Vec<String>,
    uncollected: Vec<(String, String, bool)>,
    uncollected_builds: BTreeMap<(String, String), cjin_runner::UncollectedBuild>,
    broken: Vec<String>,
    faulting: Vec<String>,
    untagged_faulting: Vec<String>,
    faulting_once: Vec<String>,
    bound_at: Option<String>,
    untraced_once: Vec<String>,
    stopping: Vec<String>,
    stop_on_listing: bool,
    other_ends_at_listing: &'a [&'static str],
    bounded_listings: Vec<String>,
    file_of_faults: Arc<Mutex<VecDeque<RunFault>>>,
    file_of_error: Option<RunFault>,
    file_of_error_after_listing: Option<(String, String, RunFault)>,
    stop_at_file_of_error: bool,
    file_of_error_clock: Option<(Arc<AtomicU64>, u64)>,
    listed: &'a Mutex<Vec<String>>,
    kill: Option<String>,
    active: std::sync::atomic::AtomicUsize,
    peak: &'a std::sync::atomic::AtomicUsize,
    started: std::sync::atomic::AtomicUsize,
    files: BTreeMap<String, Row>,
    listing_states: &'a BTreeMap<String, String>,
    prepared: &'a Mutex<Vec<usize>>,
    holders: BTreeMap<String, String>,
    holder_calls: &'a AtomicUsize,
    placed_on_listing: BTreeMap<String, String>,
    omit_from_listing: &'a [String],
    listed_before: usize,
    sparse: BTreeSet<String>,
    compiled: BTreeMap<String, Vec<String>>,
    answers: BTreeMap<(String, String), Option<bool>>,
    ting_once: BTreeSet<String>,
    ting_failed: Mutex<BTreeSet<String>>,
    started_cases: &'a Mutex<Vec<String>>,
}

impl Runners for Fakes<'_> {
    fn runner(&self, _: &str) -> &dyn Runner {
        self
    }

    fn prepare(&self, _: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, RunError> {
        self.prepared.lock().unwrap().push(jobs);
        Ok(BTreeSet::new())
    }
}

impl Fakes<'_> {
    fn note_placement_end(&self, error: &cjin_ting::TingError) {
        if self.stop_at_placement_told && !cjin_runner::stop_requested()
            && matches!(error, cjin_ting::TingError::Stopped(cjin_ting::StopKind::Told, _)
                | cjin_ting::TingError::NotReady(cjin_ting::NotReady::Stopped(cjin_ting::StopKind::Told, _, _))) {
            cjin_runner::request_stop();
        }
        note_ting_end(error);
    }

    fn check_placement(&self) {
        assert_eq!(self.started.load(std::sync::atomic::Ordering::SeqCst), 0);
        if self.bound_at_placement {
            cjin_runner::bound_invocation(std::time::Instant::now());
        }
    }
}

fn listing_matches(entries: &[String], key: &str) -> bool {
    entries.iter().any(|entry| {
        entry == key || entry.strip_suffix('/').is_some_and(|base| key == base || key.starts_with(entry.as_str()))
    })
}

impl Runner for Fakes<'_> {
    fn uncollected_builds_from(&self, _root: &str, source: &str, file: &str) -> cjin_runner::UncollectedBuild {
        self.uncollected_builds.get(&(source.into(), file.into())).copied().unwrap_or(cjin_runner::UncollectedBuild::Alone)
    }

    fn chain(&self, case: &TestCase) -> Chain {
        self.chains.get(&case.id).cloned().unwrap_or(Chain::NoChain)
    }

    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> {
        None
    }

    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> {
        self.check_placement();
        if let Some(error) = &self.placement_error {
            self.note_placement_end(error);
        }
        self.placement_error.clone()
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let key = cjin_cases::source_key(&runner.name, root);
        if self.bound_at.as_ref() == Some(&key) {
            cjin_runner::bound_invocation(std::time::Instant::now());
        }
        let first = {
            let mut listed = self.listed.lock().unwrap();
            listed.push(key.clone());
            listed.iter().filter(|entry| *entry == &key).count() == 1
        };
        if listing_matches(&self.seen_failing, &key) {
            let file = format!("{root}/src.py");
            let reads = self.listing_states.get(&file).map(|state| Row::new(WT, &file, state)).into_iter().collect();
            return Err(ListingError::Failed { message: format!("{root} does not compile"), reads });
        }
        if listing_matches(&self.failing, &key) {
            return Err(ListingError::Pending { message: format!("{root} cannot be listed"), tracer_reason: None, tests: Vec::new(), stop: None, faults: vec![], unkept: None });
        }
        if self.broken.contains(&format!("4:{key}")) {
            return Err(ListingError::Fatal(format!("{root} listing was stopped at the 360 s deadline, with every process it started.\n\
                tool fault: listing-timeout; slower path: a longer [limits] build")));
        }
        if listing_matches(&self.broken, &format!("1:{key}")) {
            return Err(ListingError::Fatal(format!("1:{root} does not compile")));
        }
        if self.broken.contains(&key) {
            return Err(ListingError::Fatal(format!("{root} does not compile")));
        }
        if self.faulting.contains(&key) || first && self.faulting_once.contains(&key) {
            return Err(ListingError::Fatal(format!("4:{root} listing was stopped at the 360 s deadline, with every process it started.\n\
                tool fault: listing-timeout; slower path: a longer [limits] build")));
        }
        if self.untagged_faulting.contains(&key) {
            return Err(ListingError::Fatal(format!("{root} tool is missing\ntool fault: tool-missing; slower path: install it")));
        }
        if self.bounded_listings.contains(&key) {
            return Err(RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text(&format!("{root} listing"), Duration::ZERO, true, "")).into());
        }
        if self.stopping.contains(&key) {
            if self.stop_on_listing && !cjin_runner::stop_requested() {
                cjin_runner::request_stop();
            }
            for _ in self.other_ends_at_listing {
                cjin_runner::note_run_end();
            }
            cjin_runner::note_run_end();
            return Err(ListingError::Pending {
                message: cjin_runner::told_to_stop(&format!("{root} listing")), tracer_reason: None, tests: Vec::new(), stop: Some(StopKind::Ended), faults: vec![], unkept: None,
            });
        }
        let tests: Vec<String> = self.results.keys().filter(|id| {
            if self.omit_from_listing.contains(id) { return false; }
            let rest = id.strip_prefix(&format!("{}:", runner.name));
            rest.is_some_and(|rest| {
                let path = rest.split("::").next().unwrap_or(rest);
                let file = self.inline.get(*id).map_or(path, String::as_str);
                !self.sparse.contains(file) && (cjin_cases::path_within(root, path) || path.ends_with('/') && cjin_cases::path_within(path.trim_end_matches('/'), root))
            })
        }).cloned().collect();
        if first && self.untraced_once.contains(&key) {
            return Err(ListingError::Pending { message: "listing pending".into(), tracer_reason: Some("listing pending".into()), tests, stop: None, faults: vec![], unkept: None });
        }
        let mut rows: Vec<Row> = tests.iter().filter_map(|test| self.files.get(test).cloned()).collect();
        let folders: Vec<Row> = rows.iter().map(|row| Row::new(cjin_rows::LIST, row.name.rsplit_once('/').map_or(".", |(f, _)| f), "-")).collect();
        rows.extend(folders);
        rows.sort();
        rows.dedup();
        let mut roles = cjin_cases::FileRoles::default();
        for test in &tests {
            let path = test.split_once(':').unwrap().1.split("::").next().unwrap();
            let path = self.inline.get(test).map_or(path, String::as_str);
            if runner.kind == "pytest" && !path.ends_with(".py") && !path.ends_with('/') {
                continue;
            }
            let role = if runner.kind == "cargo" && !path.ends_with('/') {
                cjin_cases::FileRole::ProductWithTests
            } else {
                cjin_cases::FileRole::TestFile
            };
            roles.place(path, role);
        }
        let (ignored, tests) = tests.into_iter().partition(|id| self.ignored.contains(id));
        let uncollected = self.uncollected.iter().filter(|(source, _, _)| source == &key)
            .map(|(_, path, unreadable)| Uncollected { path: path.clone(), output: "ImportError".into(), unreadable: *unreadable }).collect();
        Ok(Discovery { ignored, rows, tests, uncollected, roles, evidence: self.evidence.clone() })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        use std::sync::atomic::Ordering::SeqCst;
        if cases.iter().any(|case| self.kill.as_ref() == Some(&case.id)) {
            panic!("the proof was killed while {} ran", cases[0].id);
        }
        self.permit.start(cases)?;
        if cases.iter().all(|case| self.bounded.contains(&case.id)) {
            let message = cjin_runner::stopped_at_bound(&cases[0].id, std::time::Duration::from_secs(1));
            return Err(RunError::from(Ending::NeverStarted { message, stop: StopKind::Bound }));
        }
        self.started.fetch_add(1, SeqCst);
        self.permit.started();
        self.started_cases.lock().unwrap().extend(cases.iter().map(|case| case.id.clone()));
        if cases.iter().any(|case| self.ting_once.contains(&case.id) && self.ting_failed.lock().unwrap().insert(case.id.clone())) {
            return Err(RunError::from(Ending::Fatal("ting:Ting failed during the run".into())));
        }
        let now = self.active.fetch_add(1, SeqCst) + 1;
        self.peak.fetch_max(now, SeqCst);
        if self.parallel {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        self.active.fetch_sub(1, SeqCst);
        if cases.iter().any(|case| self.bounded.contains(&case.id)) {
            let message = cjin_runner::stopped_at_bound(&cases[0].id, std::time::Duration::from_secs(1));
            let kept = cases.iter().map(|case| {
                if self.bounded.contains(&case.id) { None } else { self.results.get(&case.id).cloned().and_then(Result::ok) }
            }).collect();
            return Err(RunError::from(Ending::Bounded { message, stop: StopKind::Bound }).with_kept(kept));
        }
        let results = cases.iter().map(|case| self.results.get(&case.id).cloned().unwrap_or_else(|| Err(RunError::unknown(&case.id)))).collect::<Result<Vec<_>, _>>();
        if matches!(&results, Err(RunError { ending: Ending::Bounded { stop: StopKind::Ended, .. }, .. })) {
            cjin_runner::note_run_end();
        }
        if self.bound_at_run_end || cases.iter().any(|case| self.bound_at_case_end == Some(case.id.as_str())) {
            cjin_runner::bound_invocation(std::time::Instant::now());
        }
        results
    }

    fn stored_file_of(&self, _case: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> {
        if let Some(error) = self.file_of_faults.lock().unwrap().pop_front() {
            return Err(error);
        }
        if let Some(error) = &self.file_of_error {
            if matches!(error, RunFault::Stopped(StopKind::Ended, _)) {
                cjin_runner::note_run_end();
            }
            return Err(error.clone());
        }
        if let Some((_, _, error)) = self.file_of_error_after_listing.as_ref().filter(|(root, id, _)| {
            id == &case.id && self.listed.lock().unwrap().contains(root)
        }) {
            if let Some((clock, value)) = &self.file_of_error_clock {
                clock.store(*value, Ordering::SeqCst);
            }
            if self.stop_at_file_of_error {
                cjin_runner::request_stop();
            }
            if matches!(error, RunFault::Stopped(StopKind::Ended, _)) {
                cjin_runner::note_run_end();
            }
            return Err(error.clone());
        }
        if let Some(file) = self.placed_on_listing.get(&case.id).filter(|_| self.listed.lock().unwrap().len() > self.listed_before) {
            return Ok(file.clone());
        }
        Ok(self.inline.get(&case.id).cloned().unwrap_or_else(|| case.file()))
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        self.holder_calls.fetch_add(1, Relaxed);
        self.holders.get(&case.id).cloned()
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.builds_from_calls.fetch_add(1, Relaxed);
        for row in self.build_rows {
            self.rows.current(row);
        }
        self.answers.get(&(case.id.clone(), file.to_string())).copied()
            .unwrap_or_else(|| self.compiled.get(&case.id).map(|files| files.iter().any(|f| f == file)))
    }
}

struct States<'a>(
    BTreeMap<String, String>, PathBuf, BTreeMap<String, String>, Option<(String, Arc<AtomicU64>)>,
    &'a Mutex<Vec<Row>>, BTreeMap<String, String>, &'a BTreeSet<String>, BTreeSet<String>, &'a AtomicUsize,
);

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
        let path = path.to_string_lossy();
        self.2.contains_key(path.as_ref()) && !self.6.contains(path.as_ref())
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
            self.8.fetch_add(1, Relaxed);
            return row.hash.clone();
        }
        self.4.lock().unwrap().push(row.clone());
        if row.kind == cjin_rows::DECL || cjin_rows::pinned(row, &self.7) {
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
    fn rows_from_reads(
        &self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() }
    }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&RunEvidence>) -> Option<String> {
        None
    }
}
