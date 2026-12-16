//! Listing and running Swift package tests, XCTest and Swift Testing both, through `swift test`, as SwiftPM is
//! normally run: untraced, since SwiftPM starts its own sandbox and Jin never switches it off (ruling 59).
mod command;
mod names;
mod package;
mod results;
mod run;

pub use names::{owner_and_name, place};
pub use package::{Package, Target};
pub use results::{filter, testing, xctest, End, Ended};
use cjin_cases::{path_within, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use cjin_ting::Ting;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// The Swift runner of one invocation: Ting, which places each listed test; the packages described; each package's
/// build (the state of every file its test targets are built from when it started); the build's jobs; and what it
/// says once per run.
pub struct Swift<'a> {
    pub ctx: Execution<'a>,
    ting: Option<&'a (dyn Ting + Sync)>,
    packages: Mutex<BTreeMap<String, Package>>,
    built: Mutex<BTreeMap<String, Result<BTreeMap<String, String>, String>>>,
    jobs: AtomicUsize,
    notes: Mutex<BTreeSet<String>>,
    driver: OnceLock<String>,
}

/// Said once per run when a Swift test ran (ruling 59).
pub const UNTRACED: &str = "swift: SwiftPM starts its own sandbox, which Jin does not switch off, so the Swift tests ran \
    untraced and the files they read while they ran were not observed; what each covers is what its test target is \
    built from.";

impl<'a> Swift<'a> {
    /// The Swift runner over `ctx`, placing listed tests with `ting` (without one, a listing is refused).
    pub fn new(ctx: Execution<'a>, ting: Option<&'a (dyn Ting + Sync)>) -> Self {
        Swift {
            ctx, ting, packages: Mutex::default(), built: Mutex::default(), jobs: AtomicUsize::new(1), notes: Mutex::default(),
            driver: OnceLock::new(),
        }
    }

    /// What this run has to say once: that Swift tests ran untraced, and the cost of each package's build.
    pub fn notes(&self) -> Vec<String> {
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }

    pub(crate) fn note(&self, line: &str) {
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(line.to_string());
    }

    /// The `swift` driver: the runner's `program`, else `swift` on `PATH`.
    fn swift(&self, runner: Option<&RunnerConfig>) -> String {
        if let Some(program) = runner.and_then(|r| r.program.clone()) {
            return program;
        }
        self.driver.get_or_init(|| "swift".into()).clone()
    }

    /// SwiftPM's build folder for the package at `root`: under Jin's state folder, never the checkout's `.build`.
    pub(crate) fn scratch(&self, root: &str) -> PathBuf {
        let name = if root.is_empty() { "_top".to_string() } else { root.replace('/', "%") };
        self.ctx.state.join("swift").join(name)
    }

    /// The package that holds `path`: the nearest folder at or above it holding `Package.swift`.
    fn package(&self, runner: &RunnerConfig, path: &str) -> Result<Package, String> {
        let top = self.ctx.evaluator.top();
        let mut root = path.to_string();
        while !top.join(&root).join("Package.swift").is_file() {
            if root.is_empty() {
                return Err(format!("{path} lies in no Swift package: no folder at or above it holds Package.swift."));
            }
            root = root.rsplit_once('/').map_or(String::new(), |(parent, _)| parent.to_string());
        }
        self.package_at(&self.swift(Some(runner)), &root)
    }

    /// The package whose `Package.swift` is in `root` (relative to the top), described once per invocation.
    fn package_at(&self, swift: &str, root: &str) -> Result<Package, String> {
        if let Some(found) = self.packages.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
            return Ok(found.clone());
        }
        let top = self.ctx.evaluator.top();
        let scratch = self.scratch(root).to_string_lossy().into_owned();
        let dump = command::run(swift, &["package", "--scratch-path", &scratch, "dump-package"], &top.join(root))?;
        let package = Package::from_dump(top, root, &dump)?;
        self.packages.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_string(), package.clone());
        Ok(package)
    }

    /// Builds the test targets of `package` once per invocation, with the jobs `prepare` was given. SwiftPM has no
    /// documented option that builds fewer than all of a package's test targets, so it builds them all and says so
    /// once, as a cost (ruling 60). Returns the state, when the build started, of every file its test targets are
    /// built from, so a run can tell a file changed since.
    fn build(&self, runner: &RunnerConfig, package: &Package) -> Result<BTreeMap<String, String>, String> {
        if let Some(done) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&package.root) {
            return done.clone();
        }
        let swift = self.swift(Some(runner));
        let mut before = BTreeMap::new();
        for target in package.targets.iter().filter(|t| t.test) {
            before.extend(self.covered(&swift, package, &target.name)?.into_iter().map(|row| (row.name, row.hash)));
        }
        let scratch = self.scratch(&package.root).to_string_lossy().into_owned();
        let jobs = self.jobs.load(Ordering::Relaxed).max(1).to_string();
        let cwd = self.ctx.evaluator.top().join(&package.root);
        let done = command::run(&swift, &["build", "--build-tests", "--scratch-path", &scratch, "--jobs", &jobs], &cwd)
            .map(|_| before).map_err(|e| format!("the Swift build of the tests of {} failed: {e}", shown(&package.root)));
        let tests = package.targets.iter().filter(|t| t.test).count();
        if done.is_ok() && tests > 1 {
            self.note(&format!(
                "swift: SwiftPM has no documented option that builds fewer than all the test targets of a package, so the \
                 build of {} built all {tests} of them (ruling 60): a cost of the run, whatever was selected.", shown(&package.root)
            ));
        }
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(package.root.clone(), done.clone());
        done
    }

    /// Builds the packages the selected `cases` need, with `jobs` build jobs, before any runs.
    pub fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<(), String> {
        self.jobs.store(jobs.max(1), Ordering::Relaxed);
        let mut wanted = BTreeMap::new();
        for (case, _) in cases {
            let Some(runner) = self.ctx.config.runner(&case.runner).filter(|r| r.kind == "swift") else { continue };
            let package = self.package(runner, &case.file())?;
            wanted.insert(package.root.clone(), (runner.clone(), package));
        }
        for (runner, package) in wanted.values() {
            self.build(runner, package)?;
        }
        Ok(())
    }

    /// What a test target covers: each file it is built from at its state now, those of the local packages whose
    /// products it uses included (inside the repository; a package outside it holds no tracked file).
    pub(crate) fn covered(&self, swift: &str, package: &Package, target: &str) -> Result<Vec<Row>, String> {
        let tracked: Vec<String> = self.ctx.tracked.iter().cloned().collect();
        let mut files: BTreeSet<String> = package.sources(target, &tracked).into_iter().collect();
        let mut todo: Vec<(Package, Vec<(String, Option<String>)>)> = vec![(package.clone(), package.products_of(target))];
        let mut seen = BTreeSet::new();
        while let Some((from, products)) = todo.pop() {
            for (product, named) in products {
                for path in from.locals_named(named.as_deref()) {
                    let Some(root) = self.inside(path) else { continue };
                    let local = self.package_at(swift, &root)?;
                    let Some(targets) = local.product(&product).cloned() else { continue };
                    for name in targets {
                        if seen.insert((root.clone(), name.clone())) {
                            files.extend(local.sources(&name, &tracked));
                            todo.push((local.clone(), local.products_of(&name)));
                        }
                    }
                }
            }
        }
        Ok(files.iter().map(|f| self.ctx.evaluator.now(WT, f)).collect())
    }

    /// `path` (absolute, as a package description gives a local package) relative to the top, when inside it.
    fn inside(&self, path: &str) -> Option<String> {
        let top = self.ctx.evaluator.top();
        let top = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
        let path = Path::new(path).canonicalize().ok()?;
        let relative = path.strip_prefix(&top).ok()?;
        Some(relative.to_string_lossy().replace('\\', "/"))
    }
}

/// A package's folder as said to the reader.
fn shown(root: &str) -> &str {
    if root.is_empty() { "the package at the top" } else { root }
}

impl Runner for Swift<'_> {
    /// The tests of the test targets inside `root`, or of the one holding `root` when it is a file or folder inside a
    /// target, after the package's test targets are built. Each test's file is where Ting says it is declared; a test
    /// Ting cannot place refuses the listing, naming it (ruling 58).
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let package = self.package(runner, root)?;
        let targets: Vec<Target> = package.targets.iter()
            .filter(|t| t.test && (path_within(root, &t.folder) || path_within(&t.folder, root))).cloned().collect();
        let mut rows = vec![self.ctx.evaluator.now(WT, &cjin_cases::path_join(&package.root, "Package.swift"))];
        let mut tests = Vec::new();
        let pending = |message: String| ListingError::Pending { message, tracer_fault: false, tests: Vec::new() };
        if targets.is_empty() {
            return Ok(Discovery { rows, tests, ignored: Vec::new() });
        }
        let ting = self.ting.ok_or_else(|| pending("the Swift runner needs Ting to place the tests SwiftPM lists (ruling 58).".into()))?;
        self.build(runner, &package).map_err(pending)?;
        let swift = self.swift(Some(runner));
        let cwd = self.ctx.evaluator.top().join(&package.root);
        let scratch = self.scratch(&package.root).to_string_lossy().into_owned();
        let listed = command::run(&swift, &["test", "list", "--skip-build", "--scratch-path", &scratch], &cwd).map_err(pending)?;
        let mut unplaced = Vec::new();
        for id in listed.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let Some(target) = targets.iter().find(|t| id.starts_with(&format!("{}.", t.name))) else { continue };
            match place(ting, &target.name, id, &target.folder) {
                Ok(file) if path_within(root, &file) || path_within(&file, root) => tests.push(format!("{}:{file}::{id}", runner.name)),
                Ok(_) => {}
                Err(why) => unplaced.push(why),
            }
        }
        if !unplaced.is_empty() {
            return Err(pending(unplaced.join("\n")));
        }
        for target in &targets {
            rows.extend(self.covered(&swift, &package, &target.name).map_err(pending)?);
            rows.extend(self.ctx.evaluator.list_rows(&target.folder));
        }
        rows.push(self.ctx.evaluator.now(cjin_rows::DECL, "platform"));
        rows.sort();
        rows.dedup();
        Ok(Discovery { rows, tests, ignored: Vec::new() })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.run_untraced(cases)
    }
}

/// The build units of the Swift packages at `roots` (relative to `top`), for `cjin init`: each target's name, folder,
/// the folders of the targets it depends on, and whether it is a test target. SwiftPM writes what describing a
/// package needs under `scratch`, never in the checkout.
pub fn units(top: &Path, roots: &[String], program: Option<&str>, scratch: &Path)
    -> Result<Vec<(String, String, Vec<String>, bool)>, String> {
    let swift = program.map(String::from).unwrap_or_else(|| "swift".into());
    let mut out = Vec::new();
    for root in roots {
        let scratch = scratch.join(root.replace('/', "%")).to_string_lossy().into_owned();
        let dump = command::run(&swift, &["package", "--scratch-path", &scratch, "dump-package"], &top.join(root))?;
        let package = Package::from_dump(top, root, &dump)?;
        for target in &package.targets {
            let deps = target.deps.iter().filter_map(|d| package.target(d)).map(|t| t.folder.clone()).collect();
            out.push((target.name.clone(), target.folder.clone(), deps, target.test));
        }
    }
    Ok(out)
}
