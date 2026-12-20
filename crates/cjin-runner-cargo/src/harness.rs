//! A private test harness can run after another build replaces the shared target.
use super::{artifacts::Artifacts, rows_from_dep_info, validated_copy, Cargo, CargoBuild, Row, RunError, TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(super) struct Harness {
    copy: PathBuf,
    compiled: Option<Vec<Row>>,
    built: SystemTime,
}

impl CargoBuild {
    /// The test binary of `<kind>/<target>` of package `root`. Before k13 a program's own tests had a library's ids
    /// (`unit/<program>`): a `unit` target this build has no library harness of, but a program harness of that name,
    /// is that program's (the k13 review: a test stored under its old id is neither lost nor run in another harness;
    /// a library of the name keeps it).
    pub(super) fn binary(&self, root: &str, kind: &str, target: &str) -> Result<&Path, String> {
        self.binaries.get(&format!("{kind}/{target}"))
            .or_else(|| (kind == "unit").then(|| self.binaries.get(&format!("bin/{target}"))).flatten())
            .map(PathBuf::as_path)
            .ok_or_else(|| format!("{root} has no {kind} target {target}"))
    }

    fn is_off(&self, kind: &str, target: &str) -> bool {
        self.off.contains(&format!("{kind}/{target}"))
            || kind == "unit" && !self.binaries.contains_key(&format!("unit/{target}")) && self.off.contains(&format!("bin/{target}"))
    }
}

impl Artifacts {
    fn stage(&mut self, runner: &Cargo, build: &CargoBuild, binary: &Path) -> Result<(), String> {
        if !self.staged.contains_key(binary) {
            let compiled = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &build.target_dir, runner.ctx.evaluator, runner.ctx.tracked)?;
            let built = match binary.metadata().and_then(|m| m.modified()) {
                Ok(time) => time,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(e) => return Err(format!("{}: {e}", binary.display())),
            };
            let copy = validated_copy(&runner.ctx, binary)?;
            self.staged.insert(binary.to_owned(), Harness { copy, compiled, built });
        }
        Ok(())
    }

    /// Only rustdoc and tests that may launch a workspace product still need shared files.
    /// A first launch can cross package boundaries before it has a recorded producer.
    pub(super) fn stage_private(&mut self, runner: &Cargo, cases: &[(TestCase, Vec<String>)]) -> Result<BTreeSet<String>, String> {
        let mut exclusive = BTreeSet::new();
        if self.locks.is_empty() {
            return Ok(exclusive);
        }
        let last = cases.iter().rev().find(|(case, _)| matches!(case.kind, TestKind::Cargo { .. }));
        for (dir, lock) in &mut self.locks {
            let products = self.files.iter().any(|(path, (_, p))| p.program.is_some() && path.starts_with(dir));
            if products || self.candidates.keys().any(|path| path.starts_with(dir)) {
                lock.last_use = last.map(|(case, _)| case.id.clone());
            }
        }
        let builds = runner.builds.lock().unwrap_or_else(|e| e.into_inner());
        let mut docs = BTreeMap::new();
        let mut nested = BTreeMap::new();
        for (case, _) in cases {
            let TestKind::Cargo { root, kind, target, .. } = &case.kind else { continue };
            let Some(Ok(build)) = builds.get(root) else { continue };
            if build.is_off(kind, target) || build.is_gone(kind, target) {
                continue;
            }
            if runner.parallel.load(std::sync::atomic::Ordering::Relaxed) && kind != "doc" {
                let binary = build.binary(root, kind, target)?;
                if *nested.entry(binary).or_insert_with(|| {
                    std::fs::read_to_string(binary.with_extension("d")).is_ok_and(|info| {
                        info.lines().any(|line| line.starts_with("# env-dep:CARGO="))
                    })
                }) {
                    exclusive.insert(case.id.clone());
                }
            }
            let dir = super::snapshot::resolved(&build.target_dir);
            if self.locks.get(&dir).is_some_and(|lock| lock.last_use.is_some()) {
                continue;
            }
            if kind == "doc" {
                docs.insert(dir, case.id.clone());
            } else {
                self.stage(runner, build, build.binary(root, kind, target)?)?;
            }
        }
        self.locks.retain(|dir, lock| {
            lock.last_use = lock.last_use.take().or_else(|| docs.remove(dir));
            lock.last_use.is_some()
        });
        Ok(exclusive)
    }

    pub(super) fn launch(&mut self, runner: &Cargo, build: &CargoBuild, case: &TestCase, rows: &mut Vec<Row>, built: &mut Vec<Row>)
        -> Result<PathBuf, RunError> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { unreachable!() };
        if build.is_off(kind, target) {
            return Err(RunError::Gone { message: format!(
                "dropped {}: the required features of {root}'s {kind} target {target} are off by default, so it is not a test target of the run; nothing runs or is stored for it",
                case.id,
            ) });
        }
        if build.is_gone(kind, target) {
            return Err(RunError::gone(&case.id));
        }
        let binary = build.binary(root, kind, target)?;
        let missing = || Self::build_output_missing(binary, &build.target_dir);
        if !self.files.contains_key(&super::snapshot::resolved(binary)) {
            return Err(missing());
        }
        self.stage(runner, build, binary)?;
        let staged = self.staged.get(binary).ok_or_else(missing)?;
        let inputs = self.harness(runner, binary)?;
        if build.unknown.is_some() || staged.compiled.is_none() || inputs.is_none() {
            self.unknown.insert(case.id.clone(), binary.display().to_string());
        } else {
            self.unknown.remove(&case.id);
        }
        built.extend(inputs.unwrap_or_default());
        let compiled = staged.compiled.as_deref().unwrap_or_default();
        built.extend(compiled.iter().cloned());
        if let Some(file) = runner.ctx.evaluator.changed_since(compiled, staged.built) {
            let why = format!("{file} changed after {} was built. Prove again when nothing is editing the tree.", case.id);
            let inputs = rows.iter().chain(built.iter()).map(|r| runner.ctx.evaluator.now(&r.kind, &r.name)).collect();
            return Err(RunError::Pending {
                message: why, fault: None, tracer_fault: false, tree_changed: true, retry_on_change: Some(inputs),
                reads: Vec::new(),
            });
        }
        let copy = staged.copy.clone();
        self.copy(binary, &copy)?;
        Ok(copy)
    }
}
