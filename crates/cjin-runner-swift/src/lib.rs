//! Listing and running Swift package tests, XCTest and Swift Testing both, through `swift test`.
mod command;
mod names;
mod package;
mod results;
mod run;

pub use names::file_of;
pub use package::{Package, Target};
pub use results::{filter, testing, xctest};
use cjin_cases::{path_within, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// The Swift runner of one invocation: the packages described and the test targets built so far.
pub struct Swift<'a> {
    pub ctx: Execution<'a>,
    packages: Mutex<BTreeMap<String, Package>>,
    built: Mutex<BTreeMap<(String, String), Result<(), String>>>,
    driver: OnceLock<String>,
    developer: OnceLock<Vec<(String, String)>>,
}

impl<'a> Swift<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Swift { ctx, packages: Mutex::default(), built: Mutex::default(), driver: OnceLock::new(), developer: OnceLock::new() }
    }

    /// The `swift` driver: the runner's `program`, else the toolchain's own (`xcrun --find swift` on macOS), whose
    /// path the tracer can follow, else `swift` on `PATH`.
    fn swift(&self, runner: Option<&RunnerConfig>) -> String {
        if let Some(program) = runner.and_then(|r| r.program.clone()) {
            return program;
        }
        self.driver.get_or_init(|| {
            let found = cfg!(target_os = "macos").then(|| {
                command::run("xcrun", &["--find", "swift"], Path::new("/"), Duration::from_secs(30)).ok()
            }).flatten();
            found.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).unwrap_or_else(|| "swift".into())
        }).clone()
    }

    /// `DEVELOPER_DIR` for a traced run on macOS, from `xcode-select -p` asked once, so the driver need not run the
    /// protected `xcode-select` itself.
    pub(crate) fn developer_dir(&self) -> Vec<(String, String)> {
        self.developer.get_or_init(|| {
            if !cfg!(target_os = "macos") {
                return Vec::new();
            }
            let dir = std::env::var("DEVELOPER_DIR").ok()
                .or_else(|| command::run("xcode-select", &["-p"], Path::new("/"), Duration::from_secs(30)).ok());
            dir.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()).map(|d| vec![("DEVELOPER_DIR".to_string(), d)]).unwrap_or_default()
        }).clone()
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
        if let Some(found) = self.packages.lock().unwrap_or_else(|e| e.into_inner()).get(&root) {
            return Ok(found.clone());
        }
        let dump = command::run(&self.swift(Some(runner)), &["package", "--disable-sandbox", "dump-package"], &top.join(&root), cjin_runner::build_limit().0)?;
        let package = Package::from_dump(top, &root, &dump)?;
        self.packages.lock().unwrap_or_else(|e| e.into_inner()).insert(root, package.clone());
        Ok(package)
    }

    /// Builds the test target `target` of `package` once per invocation (`swift build --target`, ruling 42: no other
    /// test target).
    fn build(&self, runner: &RunnerConfig, package: &Package, target: &str) -> Result<(), String> {
        let key = (package.root.clone(), target.to_string());
        if let Some(done) = self.built.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return done.clone();
        }
        let (limit, _) = cjin_runner::build_limit();
        let cwd = self.ctx.evaluator.top().join(&package.root);
        let done = command::run(&self.swift(Some(runner)), &["build", "--disable-sandbox", "--target", target], &cwd, limit)
            .map(|_| ()).map_err(|e| format!("the Swift build of test target {target} failed: {e}"));
        self.built.lock().unwrap_or_else(|e| e.into_inner()).insert(key, done.clone());
        done
    }

    /// Builds the test targets the selected `cases` need, before any runs.
    pub fn prepare(&self, cases: &[(TestCase, Vec<String>)]) -> Result<(), String> {
        let mut wanted = BTreeSet::new();
        for (case, _) in cases {
            let Some(runner) = self.ctx.config.runner(&case.runner).filter(|r| r.kind == "swift") else { continue };
            let package = self.package(runner, &case.file())?;
            if let Some(target) = package.test_target_of(&case.file()) {
                wanted.insert((runner.name.clone(), package.root.clone(), target.name.clone()));
            }
        }
        for (runner, root, target) in wanted {
            let runner = self.ctx.config.runner(&runner).ok_or("no runner")?;
            let package = self.package(runner, &root)?;
            self.build(runner, &package, &target)?;
        }
        Ok(())
    }

    /// What a test target covers: each file it is built from at its state now.
    pub(crate) fn covered(&self, package: &Package, target: &str) -> Vec<Row> {
        let tracked: Vec<String> = self.ctx.tracked.iter().cloned().collect();
        package.sources(target, &tracked).iter().map(|f| self.ctx.evaluator.now(WT, f)).collect()
    }

    /// The Swift files of a target's folder with their text.
    fn texts(&self, target: &Target) -> Vec<(String, String)> {
        let top = self.ctx.evaluator.top();
        self.ctx.tracked.iter().filter(|f| f.ends_with(".swift") && path_within(&target.folder, f))
            .filter_map(|f| std::fs::read_to_string(top.join(f)).ok().map(|text| (f.clone(), text))).collect()
    }
}

impl Runner for Swift<'_> {
    /// The tests of the test targets inside `root`, or of the one holding `root` when it is a file or folder inside a
    /// target, built first (that target only). Each test's file is the one of its target that declares it; a test whose
    /// file cannot be told refuses the listing.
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
        for target in &targets {
            self.build(runner, &package, &target.name).map_err(pending)?;
        }
        let cwd = self.ctx.evaluator.top().join(&package.root);
        let swift = self.swift(Some(runner));
        let limit = cjin_runner::build_limit().0;
        for target in &targets {
            let texts = self.texts(target);
            let listed = command::run(&swift, &["test", "list", "--skip-build", "--disable-sandbox", "--test-product", &target.name], &cwd, limit)
                .map_err(pending)?;
            let prefix = format!("{}.", target.name);
            let listed: Vec<&str> = listed.lines().map(str::trim).filter(|l| l.starts_with(&prefix)).collect();
            for id in listed {
                let file = file_of(&target.name, id, &texts).ok_or_else(|| pending(format!(
                    "{}: cannot tell which file of test target {} declares {id}; Jin finds a test's file by the type or \
                     function that declares it, and one file must declare it.", package.root, target.name
                )))?;
                if path_within(root, &file) || path_within(&file, root) {
                    tests.push(format!("{}:{file}::{id}", runner.name));
                }
            }
            rows.extend(self.covered(&package, &target.name));
            rows.extend(self.ctx.evaluator.list_rows(&target.folder));
        }
        rows.push(self.ctx.evaluator.now(cjin_rows::DECL, "platform"));
        rows.sort();
        rows.dedup();
        Ok(Discovery { rows, tests, ignored: Vec::new() })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.trace(cases)
    }
}

/// The build units of the Swift packages at `roots` (relative to `top`), for `cjin init`: each target's name, folder,
/// the folders of the targets it depends on, and whether it is a test target.
pub fn units(top: &Path, roots: &[String], program: Option<&str>) -> Result<Vec<(String, String, Vec<String>, bool)>, String> {
    let swift = program.map(String::from).unwrap_or_else(|| "swift".into());
    let mut out = Vec::new();
    for root in roots {
        let dump = command::run(&swift, &["package", "--disable-sandbox", "dump-package"], &top.join(root), cjin_runner::BUILD_DEADLINE)?;
        let package = Package::from_dump(top, root, &dump)?;
        for target in &package.targets {
            let deps = target.deps.iter().filter_map(|d| package.target(d)).map(|t| t.folder.clone()).collect();
            out.push((target.name.clone(), target.folder.clone(), deps, target.test));
        }
    }
    Ok(out)
}
