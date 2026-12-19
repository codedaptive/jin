//! Listing and running Swift package tests, XCTest and Swift Testing both, through `swift test`, as SwiftPM is
//! normally run: untraced, since SwiftPM starts its own sandbox and Jin never switches it off (ruling 59).
mod command;
mod console;
mod filter_args;
mod holders;
mod manifest;
mod names;
mod package;
mod results;
mod run;

pub use names::{owner_and_name, place, place_among};
pub use manifest::Place;
pub use package::{Package, Target};
pub use console::{said_failed, said_passed, testing_failed};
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

/// The Swift runner of one invocation: the files git can see; Ting, which places each listed test; the packages
/// described; each package's build (the state of every file its test targets are built from when it started); the
/// build's jobs; the build folder each package holds for this invocation, with its lock; and what it says once per run.
pub struct Swift<'a> {
    pub ctx: Execution<'a>,
    visible: &'a BTreeSet<String>,
    ting: Option<&'a (dyn Ting + Sync)>,
    packages: Mutex<BTreeMap<String, Package>>,
    built: Mutex<BTreeMap<String, Result<BTreeMap<String, String>, String>>>,
    jobs: AtomicUsize,
    slots: Mutex<BTreeMap<String, (PathBuf, std::fs::File)>>,
    notes: Mutex<BTreeSet<String>>,
    driver: OnceLock<String>,
    /// Candidate source files of unplaced tests, cached from `list` or persisted holders.
    unplaced_holders: Mutex<BTreeMap<String, Vec<String>>>,
    /// A plan: nothing is described or built, and no folder or lock is made (k14 review).
    planning: bool,
}

/// Said once per run when a Swift test ran (ruling 59).
pub const UNTRACED: &str = "swift: SwiftPM starts its own sandbox, which Jin does not switch off, so the Swift tests ran \
    untraced and the files they read while they ran were not observed; what each covers is what its test target is \
    built from.";

impl<'a> Swift<'a> {
    /// The Swift runner over `ctx`, with the files git can see (`visible`), placing listed tests with `ting` (without
    /// one, a listing is refused), its builds given `jobs` jobs from the first, the one before listing included.
    pub fn new(ctx: Execution<'a>, visible: &'a BTreeSet<String>, ting: Option<&'a (dyn Ting + Sync)>, jobs: usize) -> Self {
        Swift {
            ctx, visible, ting, packages: Mutex::default(), built: Mutex::default(), jobs: AtomicUsize::new(jobs.max(1)),
            slots: Mutex::default(), notes: Mutex::default(), driver: OnceLock::new(),
            unplaced_holders: Mutex::default(), planning: false,
        }
    }

    /// What this run has to say once: that Swift tests ran untraced, and the cost of each package's build.
    pub fn notes(&self) -> Vec<String> {
        self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }

    /// This runner for a plan: it runs no SwiftPM command and makes no scratch folder or lock (k14 review). What a
    /// test is built from is told from the package description a proof kept (`would_build`), and unplaced-test holders
    /// from what a proof kept (`holders::load`).
    pub fn planning(mut self) -> Self {
        self.planning = true;
        self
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

    /// SwiftPM's build folder for the package at `root`, under Jin's state folder, never the checkout's `.build`: the
    /// first of its numbered folders no other invocation holds, held (locked) by this one until it ends, so two
    /// invocations at once never build into, or run from, the same folder. Jin never waits for another (ruling 50).
    pub(crate) fn scratch(&self, root: &str) -> Result<PathBuf, String> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((dir, _)) = slots.get(root) {
            return Ok(dir.clone());
        }
        let name = if root.is_empty() { "_top".to_string() } else { root.replace('/', "%") };
        let base = self.ctx.state.join("swift").join(name);
        for n in 0.. {
            let dir = base.join(n.to_string());
            let error = |e: std::io::Error| format!("4:{}: {e}", dir.display());
            std::fs::create_dir_all(&dir).map_err(error)?;
            let file = std::fs::File::options().create(true).truncate(false).read(true).write(true).open(dir.join(".cjin-lock")).map_err(error)?;
            match file.try_lock() {
                Ok(()) => {
                    slots.insert(root.to_string(), (dir.clone(), file));
                    return Ok(dir);
                }
                Err(std::fs::TryLockError::WouldBlock) => continue,
                Err(std::fs::TryLockError::Error(e)) => return Err(error(e)),
            }
        }
        unreachable!("an unbounded range always yields")
    }

    /// The package that holds `path`: the one whose `Package.swift` is at the root of `runner` that holds it, as
    /// `jin.toml` declares the runner (a listing may be asked for a folder inside a root), never the nearest manifest
    /// (ruling 82).
    fn package(&self, runner: &RunnerConfig, path: &str) -> Result<Package, String> {
        let declared = self.ctx.config.runner(&runner.name).unwrap_or(runner);
        let root = package_root(declared, path).ok_or_else(|| format!(
            "{path} lies in no root of runner {}, so Jin cannot tell which Swift package builds it.", runner.name
        ))?;
        if !self.ctx.evaluator.top().join(&root).join("Package.swift").is_file() {
            return Err(format!("{} is a root of runner {}, but holds no Package.swift.", shown(&root), runner.name));
        }
        self.package_at(&self.swift(Some(runner)), &root)
    }

    /// The `list` rows of the folders SwiftPM takes `target`'s sources and resources from, and of every folder below
    /// them its manifest does not exclude: its own folder, or, when its manifest lists its sources, only the folders
    /// among those and its resources. A source or resource added or removed there changes them; a file added where
    /// SwiftPM takes none (beside the sources a manifest lists, or where it excludes) does not.
    fn listed(&self, target: &Target) -> Vec<Row> {
        let top = self.ctx.evaluator.top();
        let roots: Vec<&String> = match &target.listed {
            Some(listed) => listed.iter().chain(&target.resources).filter(|p| !Path::new(p).is_absolute() && top.join(p).is_dir()).collect(),
            None => vec![&target.folder],
        };
        roots.into_iter().flat_map(|root| self.ctx.evaluator.list_rows(root)).filter(|row| !target.excludes(&row.name)).collect()
    }

    /// Hash of `Package.swift` under `root` (empty when unreadable).
    fn manifest_hash(&self, root: &str) -> String {
        std::fs::read(self.ctx.evaluator.top().join(root).join("Package.swift"))
            .map(|bytes| cjin_rows::program_hash(&bytes))
            .unwrap_or_default()
    }

    /// The package whose `Package.swift` is in `root` (relative to the top, or absolute outside it), described by
    /// SwiftPM once per invocation.
    fn package_at(&self, swift: &str, root: &str) -> Result<Package, String> {
        if let Some(found) = self.packages.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
            return Ok(found.clone());
        }
        let top = self.ctx.evaluator.top();
        let manifest_hash = self.manifest_hash(root);
        let kept = self.ctx.state.join("swift").join("described").join(format!("{}.json", if root.is_empty() { "_top".to_string() } else { root.replace('/', "%") }));
        let (described, dump) = if self.planning {
            let text = std::fs::read_to_string(&kept).map_err(|_| format!("no description of {} is kept from a proof", shown(root)))?;
            let saved: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            if saved["manifest"] != manifest_hash.as_str() {
                return Err(format!("{}'s Package.swift changed since its description was kept", shown(root)));
            }
            (saved["describe"].as_str().unwrap_or_default().to_string(), saved["dump"].as_str().unwrap_or_default().to_string())
        } else {
            let scratch = self.scratch(root)?.to_string_lossy().into_owned();
            let described = command::run(swift, &["package", "--scratch-path", &scratch, "describe", "--type", "json"], &top.join(root))?;
            let dump = command::run(swift, &["package", "--scratch-path", &scratch, "dump-package"], &top.join(root))?;
            let saved = serde_json::json!({"manifest": manifest_hash, "describe": described, "dump": dump});
            if let Some(folder) = kept.parent() {
                let _ = std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&kept, saved.to_string()));
            }
            (described, dump)
        };
        let package = Package::from_describe(top, root, &described)?.with_manifest(&manifest::manifest(top, root, &dump)?);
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
        let scratch = self.scratch(&package.root)?.to_string_lossy().into_owned();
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

    /// What a test target covers: each file it is built from, as SwiftPM resolves it, at its state now: its own
    /// package's (a new file git can see included, a resource folder as the files in it), and those of the local
    /// packages whose products it uses, each found by the identity of the package its manifest names for the product,
    /// as each resolves them; and each such package's `Package.resolved` where `jin.toml` declares it. A file of a local
    /// package outside the repository counts only where `jin.toml` declares it `outside` (ruling 10), the package's
    /// folder or the file itself, as an outside row; a package that does not have the product adds nothing. And the
    /// names in the folders of the repository each of those targets takes its sources and resources from (`listed`),
    /// so a source or resource added or removed changes it, and a file added where SwiftPM takes none does not.
    pub(crate) fn covered(&self, swift: &str, package: &Package, target: &str) -> Result<Vec<Row>, String> {
        let top = self.ctx.evaluator.top();
        let declared = |file: &String| self.ctx.evaluator.declared_outside(&top.join(file));
        let pins = |root: &str| Some(cjin_cases::path_join(root, "Package.resolved")).filter(declared);
        let mut files: BTreeSet<String> = package.sources(target, self.visible).into_iter().collect();
        files.extend(pins(&package.root));
        let mut folders: Vec<Target> = package.closure(target).into_iter().cloned().collect();
        let mut todo: Vec<(Package, Vec<(String, Option<String>)>)> = vec![(package.clone(), package.product_deps(target))];
        let mut seen = BTreeSet::new();
        while let Some((from, products)) = todo.pop() {
            for (product, identity) in products {
                for (_, path) in from.locals_for(&product, identity.as_deref()) {
                    let (root, outside) = match self.inside(path) {
                        Some(root) => (root, false),
                        None => (path.clone(), true),
                    };
                    let local = match self.package_at(swift, &root) {
                        Ok(local) => local,
                        Err(_) if outside && !declared(&root) => continue,
                        Err(e) => return Err(e),
                    };
                    let Some(targets) = local.product(&product).cloned() else { continue };
                    for name in targets {
                        if seen.insert((root.clone(), name.clone())) {
                            let mut got = local.sources(&name, self.visible);
                            if outside {
                                got.retain(|f| declared(f));
                            } else {
                                folders.extend(local.closure(&name).into_iter().cloned());
                            }
                            files.extend(got);
                            files.extend(pins(&local.root));
                            todo.push((local.clone(), local.product_deps(&name)));
                        }
                    }
                }
            }
        }
        let mut rows: Vec<Row> = files.iter().map(|f| {
            let kind = if Path::new(f).is_absolute() { cjin_rows::OUT } else { WT };
            self.ctx.evaluator.now(kind, f)
        }).collect();
        for listed in folders.iter().filter(|t| !Path::new(&t.folder).is_absolute()) {
            rows.extend(self.listed(listed));
        }
        rows.sort();
        rows.dedup();
        Ok(rows)
    }

    /// `path` (absolute, as a package description gives a local package) relative to the top, when inside it.
    fn inside(&self, path: &str) -> Option<String> {
        inside_top(self.ctx.evaluator.top(), path)
    }
}

/// A package's folder as said to the reader.
fn shown(root: &str) -> &str {
    if root.is_empty() { "the package at the top" } else { root }
}

impl Runner for Swift<'_> {
    /// The tests of the test targets inside `root`, or of the one holding `root` when it is a file or folder inside a
    /// target, after the package's test targets are built. Each test's file is the one among its target's sources that
    /// Ting says declares it. A test Ting cannot place there (no such file, several, or a resource) belongs to its
    /// target as a whole (ruling 81): its file is the target's folder with a trailing `/`, and it is listed when `root`
    /// holds that folder. A listed id whose module is no test target's refuses the listing, naming it.
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let package = self.package(runner, root)?;
        let all_tests: Vec<&Target> = package.targets.iter().filter(|t| t.test).collect();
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
        let scratch = self.scratch(&package.root).map_err(pending)?.to_string_lossy().into_owned();
        let listed = command::run(&swift, &["test", "list", "--skip-build", "--scratch-path", &scratch], &cwd).map_err(pending)?;
        let mut unplaced = Vec::new();
        let mut ours: Vec<(&str, &Target)> = Vec::new();
        for id in listed.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let module = id.split(['.', '/']).next().unwrap_or(id);
            if !all_tests.iter().any(|t| t.module == module) {
                unplaced.push(format!(
                    "{id}: swift test list named it, but no test target of {} has the module {module}, so Jin cannot tell \
                     whose test it is and the listing is incomplete.", shown(&package.root)
                ));
                continue;
            }
            if let Some(target) = targets.iter().find(|t| t.module == module) {
                ours.push((id, target));
            }
        }
        let mut found: BTreeMap<&str, BTreeMap<String, Vec<cjin_ting::Declaration>>> = BTreeMap::new();
        for target in &targets {
            let names: BTreeSet<String> = ours.iter().filter(|(_, t)| t.name == target.name)
                .filter_map(|(id, t)| owner_and_name(&t.module, id).map(|(_, name)| name)).collect();
            if names.is_empty() {
                continue;
            }
            let names: Vec<String> = names.into_iter().collect();
            let answer = ting.declared_all(&names, &target.folder).map_err(|e| pending(format!(
                "Ting cannot say where the tests of {} are declared ({e}), so its listing is incomplete. Run ccting sync, then \
                 list again.", target.folder
            )))?;
            found.insert(target.name.as_str(), answer);
        }
        if !unplaced.is_empty() {
            return Err(pending(unplaced.join("\n")));
        }
        let mut new_holders = BTreeMap::new();
        for (id, target) in ours {
            let name = owner_and_name(&target.module, id).map(|(_, name)| name).unwrap_or_default();
            let declared: Vec<cjin_ting::Declaration> = found.get(target.name.as_str()).and_then(|f| f.get(&name)).into_iter().flatten()
                .filter(|d| target.declares(&d.path)).cloned().collect();
            match names::place_among(&declared, &target.module, id, &target.folder) {
                Ok(file) if path_within(root, &file) || path_within(&file, root) => tests.push(format!("{}:{file}::{id}", runner.name)),
                Ok(_) => {}
                Err(_) if path_within(root, &target.folder) || path_within(&target.folder, root) => {
                    let test_id = format!("{}:{}/::{id}", runner.name, target.folder);
                    let sources: Vec<String> = target.files.iter().filter(|f| target.declares(f) && f.ends_with(".swift")).cloned().collect();
                    let named: Vec<String> = sources.iter().filter(|f| declared.iter().any(|d| &d.path == *f)).cloned().collect();
                    let candidates = if named.is_empty() { sources } else { named };
                    self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).insert(test_id.clone(), candidates.clone());
                    new_holders.insert(test_id.clone(), candidates);
                    tests.push(test_id);
                }
                Err(_) => {}
            }
        }
        if !self.planning {
            let folders: Vec<String> = targets.iter().map(|t| t.folder.clone()).collect();
            holders::save(self.ctx.state, &package.root, &self.manifest_hash(&package.root), &folders, &new_holders);
        }
        for target in &targets {
            rows.extend(self.covered(&swift, &package, &target.name).map_err(pending)?);
            rows.extend(self.listed(target));
        }
        rows.push(self.ctx.evaluator.now(cjin_rows::DECL, "platform"));
        rows.sort();
        rows.dedup();
        Ok(Discovery { rows, tests, ignored: Vec::new() })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.run_untraced(cases)
    }

    fn stored_file_of(&self, _case: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }

    /// Whether the test target of `case`, as SwiftPM resolves it now, is built from `file`: one of the sources or
    /// resources it covers (`covered`), its dependencies' and its local products' included. A file SwiftPM does not
    /// build (no source it compiles, no resource it copies, or one its manifest excludes) is not. None when the
    /// package cannot be described.
    fn may_hold(&self, case: &TestCase, file: &str) -> Option<bool> {
        Some(self.holders(case)?.iter().any(|f| f == file))
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        match self.holders(case)?.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        if self.planning {
            return self.would_build(case, file);
        }
        let runner = self.ctx.config.runner(&case.runner)?;
        let package = self.package(runner, &case.file()).ok()?;
        let target = package.test_target_of(&case.file())?.name.clone();
        let rows = self.covered(&self.swift(Some(runner)), &package, &target).ok()?;
        Some(rows.iter().any(|row| row.kind == WT && row.name == file))
    }
}

impl Swift<'_> {
    /// For a plan, which runs no SwiftPM command (k14 review): whether `case`'s test is built from `file`, told from
    /// the description of its package a proof kept, while its `Package.swift` is unchanged. A target of its closure
    /// builds the file when the description lists it, or when it lies in that target's sources (its folder, or the
    /// paths its manifest lists) with a source's extension and no exclusion, or in one of its resources. None when no
    /// description is kept, or the file lies in no target of the package.
    fn would_build(&self, case: &TestCase, file: &str) -> Option<bool> {
        let runner = self.ctx.config.runner(&case.runner)?;
        let package = self.package(runner, &case.file()).ok()?;
        let target = package.test_target_of(&case.file())?.name.clone();
        const SOURCES: [&str; 10] = ["swift", "c", "cc", "cpp", "cxx", "m", "mm", "s", "S", "h"];
        let source = file.rsplit_once('.').is_some_and(|(_, ext)| SOURCES.contains(&ext));
        let takes = |t: &Target| t.holds(file) || t.resources.iter().any(|r| path_within(r, file)) || source && !t.excludes(file)
            && match &t.listed { Some(listed) => listed.iter().any(|p| path_within(p, file)), None => path_within(&t.folder, file) };
        if package.closure(&target).into_iter().any(takes) {
            return Some(true);
        }
        package.targets.iter().any(|t| path_within(&t.folder, file)).then_some(false)
    }

    /// The sources of the test target of `case` (a test listed under its target's folder) that may hold it: cached
    /// from `list` or persisted holders (including during `--plan`); otherwise those in which Ting declares its
    /// function or method name under any owner, or every source the target is compiled from. None when the package
    /// cannot be described or Ting cannot answer.
    fn holders(&self, case: &TestCase) -> Option<Vec<String>> {
        if let Some(cached) = self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).get(&case.id) {
            return Some(cached.clone());
        }
        let cjin_cases::TestKind::Swift { node } = &case.kind else { return None };
        let runner = self.ctx.config.runner(&case.runner)?;
        let folder = case.file();
        let folder = folder.trim_end_matches('/');
        let package = self.package(runner, folder).ok()?;
        let target = package.targets.iter().find(|t| t.test && t.folder == folder)?;
        let sources: Vec<String> = target.files.iter().filter(|f| target.declares(f) && f.ends_with(".swift")).cloned().collect();
        let saved = holders::load(self.ctx.state, &package.root, &self.manifest_hash(&package.root));
        if let Some(found) = saved.get(&case.id) {
            let top = self.ctx.evaluator.top();
            let kept: Vec<String> = found.iter().filter(|f| sources.contains(*f) && top.join(f).is_file()).cloned().collect();
            if !kept.is_empty() {
                self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), kept.clone());
                return Some(kept);
            }
        }
        if self.planning {
            return None;
        }
        let id = node.split_once("::").map_or(node.as_str(), |(_, id)| id);
        let name = owner_and_name(&target.module, id).map(|(_, name)| name)?;
        let found = self.ting?.declared_all(std::slice::from_ref(&name), &target.folder).ok()?;
        let named: Vec<String> = sources.iter().filter(|f| found.get(&name).into_iter().flatten().any(|d| &d.path == *f)).cloned().collect();
        let candidates = if named.is_empty() { sources } else { named };
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), candidates.clone());
        Some(candidates)
    }
}

/// The build units of the Swift packages at `roots` (relative to `top`), for `cjin init`: each target's name, folder,
/// the folders of the targets it depends on (of its own package, and of the products of local packages inside the
/// repository it uses, found by package identity), and whether it is a test target, as its manifest declares them
/// (`swift package dump-package`). SwiftPM writes what reading a manifest needs under `scratch`, never in the checkout.
pub fn units(top: &Path, roots: &[String], program: Option<&str>, scratch: &Path)
    -> Result<Vec<(String, String, Vec<String>, bool)>, String> {
    let mut read: BTreeMap<String, manifest::Manifest> = BTreeMap::new();
    let mut out = Vec::new();
    for root in roots {
        let found = dumped(top, root, program, scratch, &mut read)?;
        for place in &found.places {
            let mut deps: Vec<String> = place.deps.iter()
                .filter_map(|d| found.places.iter().find(|p| &p.name == d)).map(|p| p.folder.clone()).collect();
            for (product, identity) in &place.products {
                for (_, path) in manifest::locals_for(&found.locals, product, identity.as_deref()) {
                    let Some(local) = inside_top(top, path) else { continue };
                    let Ok(other) = dumped(top, &local, program, scratch, &mut read) else { continue };
                    let Some((_, targets)) = other.products.iter().find(|(name, _)| name == product) else { continue };
                    deps.extend(targets.iter().filter_map(|t| other.places.iter().find(|p| &p.name == t)).map(|p| p.folder.clone()));
                }
            }
            deps.sort();
            deps.dedup();
            out.push((place.name.clone(), place.folder.clone(), deps, place.test));
        }
    }
    Ok(out)
}

/// The targets of the package at `root` (a runner's root, `package_root`) as its manifest declares them, each with
/// what decides its sources (its folder, what it excludes, the sources it lists): for `cjin new-test`, which says
/// where SwiftPM builds a new file.
pub fn places(top: &Path, root: &str, program: Option<&str>, scratch: &Path) -> Result<Vec<Place>, String> {
    Ok(dumped(top, root, program, scratch, &mut BTreeMap::new())?.places)
}

/// The manifest of the package at `root`, read once (`swift package dump-package`).
fn dumped(top: &Path, root: &str, program: Option<&str>, scratch: &Path, read: &mut BTreeMap<String, manifest::Manifest>)
    -> Result<manifest::Manifest, String> {
    if let Some(found) = read.get(root) {
        return Ok(found.clone());
    }
    let swift = program.map(String::from).unwrap_or_else(|| "swift".into());
    let scratch = scratch.join(root.replace('/', "%")).to_string_lossy().into_owned();
    let dump = command::run(&swift, &["package", "--scratch-path", &scratch, "dump-package"], &top.join(root))?;
    let found = manifest::manifest(top, root, &dump)?;
    read.insert(root.to_string(), found.clone());
    Ok(found)
}

/// The folder of the Swift package that builds `path` (a file or folder relative to the top; a trailing `/` is the
/// folder): the longest root of `runner` that holds it, whose `Package.swift` lists, builds and runs every test under
/// it (ruling 82). A nested `Package.swift` is a package of its own only when `jin.toml` lists its folder as a root.
/// None when no root holds `path`.
pub fn package_root(runner: &RunnerConfig, path: &str) -> Option<String> {
    let path = path.trim_end_matches('/');
    runner.roots.iter().map(|root| root.path.as_str()).filter(|root| path_within(root, path)).max_by_key(|root| root.len()).map(String::from)
}

/// `path` (absolute) relative to `top`, when inside it.
fn inside_top(top: &Path, path: &str) -> Option<String> {
    let top = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
    let path = Path::new(path).canonicalize().ok()?;
    Some(path.strip_prefix(&top).ok()?.to_string_lossy().replace('\\', "/"))
}
