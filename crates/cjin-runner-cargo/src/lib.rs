//! The cargo runner and the compilation records it reuses.
mod artifacts;
mod file;
mod source;
mod target_lock;
mod harness;
mod build_files;
mod snapshot;
mod candidates;
mod products;
mod rebuild;
mod provenance;
mod compilation;
mod compiled_inputs;
mod selection;
mod kept_failures;
mod place;
mod place_names;
mod kept_places;
mod build_cargo;
mod cargo_build;
mod cargo_graph;
mod cargo_list;
mod doctest;
mod library;
mod libtest_args;
mod libtest_run;
mod libtest_runs;
mod measured;
mod merge_runs;
mod plan_runs;
mod run_part;
mod links;
mod list_doctests;
mod pinned_elsewhere;
mod rows_from_dep_info;
mod run_command;
mod validated_copy;
mod workspace_meta;
mod packages;
mod roots;
pub use packages::packages;
pub use roots::package_roots;
use build_cargo::{build_cargo, cargo};
use cargo_build::CargoBuild;
use cargo_list::cargo_list;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use rows_from_dep_info::rows_from_dep_info;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use validated_copy::{toolchain_env, validated_copy};
/// Built binaries and workspace metadata live for one invocation.
pub struct Cargo<'a> {
    ctx: Execution<'a>,
    visible: &'a BTreeSet<String>,
    reads: Option<&'a (dyn cjin_store::BuildReads + Sync)>,
    outputs: Mutex<artifacts::Artifacts>,
    parallel: std::sync::atomic::AtomicBool,
    access: std::sync::RwLock<()>,
    builds: Mutex<HashMap<String, Result<CargoBuild, String>>>,
    metadata: Mutex<HashMap<PathBuf, Arc<serde_json::Value>>>,
    listing_only: bool,
    ting: Option<&'a (dyn cjin_ting::Ting + Sync)>,
    /// Where Ting placed each listed test, by id (ruling 58): a file, or the folder of the test target a test Ting
    /// cannot place belongs to, ending in `/` (ruling 81).
    placed: Mutex<HashMap<String, String>>,
    /// The files known by what compiled them to hold a test module alone: compiled into a test harness, not into the
    /// library or program itself (ruling 77).
    modules: Mutex<BTreeSet<String>>,
    /// The build folder of this invocation's own, when another cjin held the workspace's (`hold_target`).
    slot: Mutex<Option<PathBuf>>,
    /// What this run has to say once.
    notes: Mutex<Vec<String>>,
    /// What the compiler read for each local package this invocation built, by cargo's id: for what is linked into its
    /// users, its library and build script apart (ruling 79).
    compiled: Mutex<HashMap<String, compiled_inputs::Compiled>>,
    /// The packages whose kept placements were read this invocation.
    places_loaded: Mutex<BTreeSet<String>>,
}
impl<'a> Cargo<'a> {
    /// Starts with empty build and metadata caches.
    pub fn new(ctx: Execution<'a>, visible: &'a BTreeSet<String>) -> Self {
        Self { ctx, visible, parallel: Default::default(), access: Default::default(), reads: None, outputs: Mutex::default(), builds: Mutex::default(), metadata: Mutex::default(), listing_only: false, ting: None, placed: Mutex::default(), modules: Mutex::default(), slot: Mutex::default(), notes: Mutex::default(), compiled: Mutex::default(), places_loaded: Mutex::default() }
    }
    /// Use the repository's compilation evidence for harnesses and products alike.
    pub fn with_build_reads(mut self, reads: &'a (dyn cjin_store::BuildReads + Sync)) -> Self {
        self.reads = Some(reads);
        self
    }
    /// What this run has to say once: a build folder of its own taken because another cjin held the workspace's.
    pub fn notes(&self) -> Vec<String> {
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    /// Asks `ting` where each listed test is declared (ruling 58), many tests to a question (ruling 70).
    pub fn with_ting(mut self, ting: &'a (dyn cjin_ting::Ting + Sync)) -> Self {
        self.ting = Some(ting);
        self
    }
    /// Builds only what listing the tests needs (ruling 70): the test targets, and the library and programs on their
    /// own, which tell a test module of any name (ruling 77), untraced, with no example and no doctest; a doctest is
    /// never listed. For `cjin init`, which runs nothing.
    pub fn listing_only(mut self) -> Self {
        self.listing_only = true;
        self.reads = None;
        self
    }
}
impl Runner for Cargo<'_> {
    fn file_of(&self, case: &TestCase) -> Result<String, String> {
        self.test_file(case)
    }

    fn is_test_module(&self, file: &str) -> bool {
        Cargo::is_test_module(self, file)
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let ctx = &self.ctx;
        let build = build_cargo(self, root)?;
        let mut tests = Vec::new();
        let pending = |message, tests| ListingError::Pending { message, tracer_fault: true, tests };
        if let Some(why) = &build.unknown {
            return Err(pending(why.clone(), Vec::new()));
        }
        let mut ignored = Vec::new();
        let mut rows = build.graph.clone();
        rows.extend(build.library.iter().cloned());
        let mut compiled: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (target, binary) in &build.binaries {
            rows.extend(self.outputs.lock().unwrap_or_else(|e| e.into_inner()).harness(self, binary)?);
            let names = cargo_list(binary, &ctx.evaluator.top().join(root)).map_err(|e| pending(e, tests.clone()))?;
            for (name, skip) in names {
                let id = format!("{}:{root}/{target}::{name}", runner.name);
                if skip {
                    ignored.push(id)
                } else {
                    tests.push(id)
                }
            }
            let info = binary.with_extension("d");
            let Some(read) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, ctx.evaluator)? else {
                return Err(pending(format!("{}: the dep-info Cargo wrote for {root}/{target} is gone, so what it was built from is unknown. Prove again when no other cargo is building in {}.",
                    info.display(), build.target_dir.display()), tests.clone()));
            };
            let files: BTreeSet<String> = read.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect();
            if let Some(normal) = build.normal.get(target) {
                self.modules.lock().unwrap_or_else(|e| e.into_inner())
                    .extend(files.iter().filter(|f| f.ends_with(".rs") && !normal.contains(*f)).cloned());
            }
            compiled.insert(target.clone(), files);
            rows.extend(read);
        }
        if build.has_lib && !self.listing_only {
            let names = build.doc_names(ctx.evaluator.top(), root).map_err(|e| pending(e, tests.clone()))?;
            tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
        }
        self.place(runner, &tests, &compiled).map_err(|e| pending(e, Vec::new()))?;
        rows.extend(build_level_rows(ctx, root));
        rows.extend(ctx.evaluator.list_rows(root));
        self.keep_places(root, &tests, &rows).map_err(|e| pending(e, Vec::new()))?;
        Ok(Discovery { rows, tests, ignored })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let case = cases.first().ok_or_else(|| "empty cargo selection".to_string())?;
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id).into());
        };
        let names = cases.iter().map(|c| match &c.kind {
            TestKind::Cargo { root: r, kind: k, target: t, name }
                if c.runner == case.runner && r == root && k == kind && t == target => Ok(name.as_str()),
            _ => Err(format!("{} is outside the selected cargo target", c.id)),
        }).collect::<Result<Vec<_>, _>>()?;
        if kind == "doc" && names.len() != 1 { return Err("rustdoc requires an isolated example".to_string().into()); }
        self.trace(cases, &names)
    }
}
/// The rows every cargo test of `root` shares: its manifest, the workspace manifest and cargo's configuration. The
/// lock file, the toolchain pin, rustc's version, the compiler variables and the platform are not among them: a new
/// compiler or package makes no result stale.
fn build_level_rows(ctx: &Execution<'_>, root: &str) -> Vec<Row> {
    [cjin_cases::path_join(root, "Cargo.toml"), "Cargo.toml".into(), ".cargo/config.toml".into(), ".cargo/config".into()]
        .iter()
        .map(|f| ctx.evaluator.now(WT, f))
        .collect()
}
