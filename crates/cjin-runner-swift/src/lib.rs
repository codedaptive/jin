mod build;
mod built;
mod built_for;
mod caches;
mod covers_of;
mod drop_stale_listing;
mod evicted;
mod forget_listings;
mod listed_now;
mod package_name;
mod package_cache;
mod record;
mod record_of;
mod scratch;
mod same_manifest;
mod stale_targets;
mod started_line;
mod working_place;
mod test_builds;
mod with_base;
pub use record::Record;
pub use built::Built;
pub use test_builds::TestBuilds;
mod learn;
mod console;
mod filter_args;
mod holders;
mod manifest;
mod manifest_state;
mod names;
mod note_held;
#[cfg(test)]
mod note_held_tests;
mod package;
mod once;
mod place_listed;
mod placed;
mod results;
mod run;
mod finished;
mod moved_since_build;
mod reported;
mod result;
mod selected_ids;
mod test_ended;
mod held_by;
mod sole_source;
mod stored_file;
mod unplaced_holders;
#[cfg(test)]
mod stored_file_tests;

pub use names::{owner_and_name, place, place_among};
pub use manifest::Place;
pub use package::{Package, Target};
pub use console::{said_failed, said_passed, testing_failed};
pub use results::{filter, testing, xctest, End, Ended};
use cjin_cases::{path_within, RunnerConfig, TestCase};
use cjin_execution::Execution;
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_ting::{Ting, TingError};
use once::once;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

mod on_disk;
use build::{Build, Untracked};
pub use on_disk::on_disk;

pub struct Swift<'a> {
    pub ctx: Execution<'a>,
    ting: Option<&'a (dyn Ting + Sync)>,
    ting_failed: OnceLock<TingError>,
    packages: Mutex<BTreeMap<String, Package>>,
    listings: Mutex<BTreeMap<String, String>>,
    covers: Mutex<BTreeMap<(String, String), (Vec<Row>, BTreeSet<String>)>>,
    placed: Mutex<placed::Placed>,
    built: Mutex<BTreeMap<String, Result<Build, String>>>,
    jobs: AtomicUsize,
    builds: TestBuilds,
    base_fault: Option<String>,
    notes: Mutex<BTreeSet<String>>,
    driver: OnceLock<String>,
    unplaced_holders: Mutex<BTreeMap<String, Vec<String>>>,
    planning: bool,
}

/// Said once per run when a Swift test ran (ruling 59).
pub const UNTRACED: &str = "swift: SwiftPM starts its own sandbox, which Jin does not switch off, so the Swift tests ran \
    untraced and the files they read while they ran were not observed; what each covers is what its test target is \
    built from.";

impl<'a> Swift<'a> {
    pub fn new(ctx: Execution<'a>, ting: Option<&'a (dyn Ting + Sync)>, jobs: usize) -> Self {
        Swift {
            builds: TestBuilds::new(ctx.state, ctx.evaluator.top(), None), base_fault: None,
            ctx, ting, ting_failed: OnceLock::new(), packages: Mutex::default(),
            listings: Mutex::default(), covers: Mutex::default(), placed: Mutex::default(),
            built: Mutex::default(), jobs: AtomicUsize::new(jobs.max(1)),
            notes: Mutex::default(), driver: OnceLock::new(),
            unplaced_holders: Mutex::default(), planning: false,
        }
    }

    pub fn notes(&self) -> Vec<String> {
        let mut notes: Vec<_> = self.notes.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect();
        notes.extend(self.builds.fallback.get().cloned());
        notes.extend(cjin_runner::take_held_open_line());
        notes.extend(cjin_runner::take_removal_lines());
        notes
    }

    pub fn planning(mut self) -> Self {
        self.planning = true;
        self.builds = TestBuilds::new(self.ctx.state, self.ctx.evaluator.top(), None);
        self.base_fault = None;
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

    fn package_at(&self, swift: &str, root: &str) -> Result<Package, String> {
        if let Some(found) = self.packages.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
            return Ok(found.clone());
        }
        let top = self.ctx.evaluator.top();
        let manifest_hash = manifest_hash(top, root);
        let kept = self.ctx.state.join("swift").join("described").join(format!("{}.json", package_name::package_name(root)));
        let (described, dump) = if self.planning {
            let text = std::fs::read_to_string(&kept).map_err(|_| format!("no description of {} is kept from a proof", shown(root)))?;
            let saved: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            if saved["manifest"].as_str().is_none_or(|kept| !same_manifest::same_manifest(kept, &manifest_hash)) {
                return Err(format!("{}'s Package.swift changed since its description was kept", shown(root)));
            }
            (saved["describe"].as_str().unwrap_or_default().to_string(), saved["dump"].as_str().unwrap_or_default().to_string())
        } else {
            let scratch = self.scratch(root)?.to_string_lossy().into_owned();
            let cache = self.package_cache();
            let described = learn::learn(swift, &["package", "--scratch-path", &scratch, "--cache-path", &cache, "describe", "--type", "json"], &top.join(root))?;
            let dump = learn::learn(swift, &["package", "--scratch-path", &scratch, "--cache-path", &cache, "dump-package"], &top.join(root))?;
            (described, dump)
        };
        let package = Package::from_describe(top, root, &described)?.with_manifest(&manifest::manifest(top, root, &dump)?);
        if !self.planning && package.targets.iter().all(|target| {
            package.sources(&target.name, self.ctx.tracked, |file| on_disk(top, file)).1.iter()
                .all(|file| self.ctx.evaluator.declared_outside(&top.join(file)))
        }) {
            let saved = serde_json::json!({"manifest": manifest_hash, "describe": described, "dump": dump});
            if let Some(folder) = kept.parent() {
                let _ = std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&kept, saved.to_string()));
            }
        }
        self.packages.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_string(), package.clone());
        Ok(package)
    }

    pub fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<(), String> {
        self.jobs.store(jobs.max(1), Ordering::Relaxed);
        let mut wanted = BTreeMap::new();
        for (case, _) in cases {
            let Some(runner) = self.ctx.config.runner(&case.runner).filter(|r| r.kind == "swift") else { continue };
            let package = self.package(runner, &case.file())?;
            wanted.insert(package.root.clone(), (runner.clone(), package));
        }
        for (runner, package) in wanted.values() {
            self.build(runner, package, "build-timeout")?;
        }
        Ok(())
    }

    pub(crate) fn covered(&self, swift: &str, package: &Package, target: &str) -> Result<(Vec<Row>, BTreeSet<String>), String> {
        let top = self.ctx.evaluator.top();
        let declared = |file: &String| self.ctx.evaluator.declared_outside(&top.join(file));
        let pins = |root: &str| Some(cjin_cases::path_join(root, "Package.resolved")).filter(declared);
        let disk = |file: &str| on_disk(top, file);
        let (members, extra) = package.sources(target, self.ctx.tracked, disk);
        let mut untracked = BTreeSet::from_iter(extra);
        let mut files = BTreeSet::from_iter(members);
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
                            let (mut got, extra) = local.sources(&name, self.ctx.tracked, disk);
                            untracked.extend(extra);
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
        let (declared_files, untracked): (BTreeSet<_>, _) = untracked.into_iter().partition(declared);
        files.extend(declared_files);
        let mut rows: Vec<Row> = files.iter().map(|f| {
            let kind = if Path::new(f).is_absolute() { cjin_rows::OUT } else { WT };
            self.ctx.evaluator.now(kind, f)
        }).collect();
        for listed in folders.iter().filter(|t| !Path::new(&t.folder).is_absolute()) {
            rows.extend(self.listed(listed));
        }
        rows.sort();
        rows.dedup();
        Ok((rows, untracked))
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
    fn ting_not_ready(&self) -> Option<TingError> { self.ting_failed.get().cloned() }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let swift = self.swift(Some(runner));
        let package = self.drop_stale_listing(&swift, self.package(runner, root)?)?;
        let all_tests: Vec<&Target> = package.targets.iter().filter(|t| t.test).collect();
        let targets: Vec<Target> = package.targets.iter()
            .filter(|t| t.test && (path_within(root, &t.folder) || path_within(&t.folder, root))).cloned().collect();
        let mut rows = vec![self.ctx.evaluator.now(WT, &cjin_cases::path_join(&package.root, "Package.swift"))];
        let pending = |message: String| ListingError::Pending { message, tracer_fault: false, tests: Vec::new() };
        if targets.is_empty() {
            return Ok(Discovery { rows, tests: Vec::new(), ignored: Vec::new() });
        }
        if self.planning {
            return Err(pending(format!(
                "{}: listing its tests needs a build, and a call that writes nothing builds nothing, so its tests are not yet known. Next: cjin prove.",
                shown(&package.root)
            )));
        }
        let (_, read) = self.build(runner, &package, "listing-timeout")?;
        let mut untracked: BTreeSet<String> = read.into_values().flatten().collect();
        for target in &all_tests {
            let (members, extra) = self.covers_of(&swift, &package, target).map_err(pending)?;
            if targets.iter().any(|t| t.name == target.name) {
                rows.extend(members);
                untracked.extend(extra);
            }
        }
        let scratch = self.scratch(&package.root).map_err(pending)?;
        let listed = once(&self.listings, package.root.clone(), || self.listed_now(&swift, &scratch, &package.root))
            .map_err(|e| if e.starts_with("1:") || e.starts_with("4:") { ListingError::Fatal(e) } else { pending(e) })?;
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
        if !unplaced.is_empty() {
            return Err(pending(unplaced.join("\n")));
        }
        let (tests, new_holders, failed) = place_listed::place_listed(self.available_ting(), &runner.name, root, &targets, &ours, &self.placed);
        if let Some(error) = failed {
            let _ = self.ting_failed.set(error);
        }
        if untracked.is_empty() {
            let folders: Vec<String> = targets.iter().map(|t| t.folder.clone()).collect();
            holders::save(self.ctx.state, &package.root, &manifest_hash(self.ctx.evaluator.top(), &package.root), &folders, &new_holders);
        }
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).extend(new_holders);
        rows.extend(untracked.iter().map(|file| self.ctx.evaluator.now(WT, file)));
        rows.push(self.ctx.evaluator.now(cjin_rows::DECL, "platform"));
        rows.sort();
        rows.dedup();
        Ok(Discovery { rows, tests, ignored: Vec::new() })
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.run_untraced(cases)
    }

    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        Ok(stored_file::stored_file(self.ctx.config, self.ctx.evaluator.top(), self.ctx.state, case))
    }

    fn may_hold(&self, case: &TestCase, file: &str) -> Option<bool> {
        Some(held_by::held_by(&self.holders(case)?, file))
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        let holders = self.holders(case)?;
        sole_source::sole_source(&holders, &self.unplaced_target(case)?.1)
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        if self.planning {
            return self.would_build(case, file);
        }
        let runner = self.ctx.config.runner(&case.runner)?;
        let swift = self.swift(Some(runner));
        let package = self.drop_stale_listing(&swift, self.package(runner, &case.file()).ok()?).ok()?;
        let target = package.test_target_of(&case.file())?;
        let (rows, _) = self.covers_of(&swift, &package, target).ok()?;
        Some(rows.iter().any(|row| row.kind == WT && row.name == file))
    }

    fn chain(&self, _case: &TestCase) -> Chain {
        Chain::NoChain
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

    fn available_ting(&self) -> Option<&dyn Ting> {
        if self.ting_failed.get().is_some() { return None; }
        Some(self.ting?)
    }

    fn holders(&self, case: &TestCase) -> Option<Vec<String>> {
        if let Some(cached) = self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).get(&case.id) {
            return Some(cached.clone());
        }
        let (root, target) = self.unplaced_target(case)?;
        let top = self.ctx.evaluator.top();
        let saved = holders::load(self.ctx.state, &root, &manifest_hash(top, &root));
        let found = unplaced_holders::unplaced_holders(saved.get(&case.id).map(Vec::as_slice), &target, |f| top.join(f).exists());
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), found.clone());
        Some(found)
    }

    fn unplaced_target(&self, case: &TestCase) -> Option<(String, Target)> {
        if !matches!(&case.kind, cjin_cases::TestKind::Swift { .. }) { return None; }
        let runner = self.ctx.config.runner(&case.runner)?;
        let folder = case.file();
        let folder = folder.trim_end_matches('/');
        let package = self.package(runner, folder).ok()?;
        let target = package.targets.iter().find(|t| t.test && t.folder == folder)?.clone();
        Some((package.root, target))
    }
}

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
                    deps.extend(targets.iter().filter_map(|t| other.places.iter().find(|p| p.library && &p.name == t)).map(|p| p.folder.clone()));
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

fn dumped(top: &Path, root: &str, program: Option<&str>, scratch: &Path, read: &mut BTreeMap<String, manifest::Manifest>)
    -> Result<manifest::Manifest, String> {
    if let Some(found) = read.get(root) {
        return Ok(found.clone());
    }
    let swift = program.map(String::from).unwrap_or_else(|| "swift".into());
    let scratch = scratch.join(package_name::package_name(root)).to_string_lossy().into_owned();
    let dump = learn::learn(&swift, &["package", "--scratch-path", &scratch, "dump-package"], &top.join(root))?;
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

fn manifest_hash(top: &Path, root: &str) -> String {
    manifest_state::manifest_state(std::fs::read(top.join(root).join("Package.swift")))
}

/// `path` (absolute) relative to `top`, when inside it.
fn inside_top(top: &Path, path: &str) -> Option<String> {
    let top = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
    let path = Path::new(path).canonicalize().ok()?;
    Some(path.strip_prefix(&top).ok()?.to_string_lossy().replace('\\', "/"))
}
