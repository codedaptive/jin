use super::{artifacts::Artifacts, cargo_path, dep_rows, validated_copy, Cargo, CargoBuild, DepRows, Row, RunError, TestCase, TestKind};
use cjin_rows::{RowSource, RunEvidence};
use cjin_runner::Ending;
use plain_path::canonical;
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, sync::Arc, time::SystemTime};

pub(super) struct Harness {
    copy: PathBuf,
    compiled: Option<Vec<Row>>,
    built: SystemTime,
    evidence: Option<Arc<RunEvidence>>,
}

impl Harness {
    fn needs_restage(&self, writer: Option<&Arc<RunEvidence>>) -> bool {
        self.evidence.as_ref().map(Arc::as_ptr) != writer.map(Arc::as_ptr)
    }

    fn changed_since(&self, evaluator: &dyn RowSource) -> Option<String> {
        evaluator.changed_since(self.compiled.as_deref().unwrap_or_default(), self.built, self.evidence.as_deref())
    }
}

impl CargoBuild {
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
    fn stage(&mut self, runner: &Cargo, build: &CargoBuild, binary: &Path, image: &Path) -> Result<(), String> {
        let evidence = runner.build_evidence.lock().unwrap_or_else(|e| e.into_inner()).by_image.get(image).cloned();
        if self.staged.get(image).is_none_or(|staged| staged.needs_restage(evidence.as_ref())) {
            self.staged.remove(image);
            let compiled = match dep_rows(&[binary.with_extension("d")], &build.workspace, &build.target_dir, runner.ctx.evaluator, runner.ctx.tracked) {
                DepRows::Read(rows) => Some(rows),
                DepRows::Unknown(_) => None,
            };
            let built = match binary.metadata().and_then(|m| m.modified()) {
                Ok(time) => time,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(e) => return Err(format!("{}: {e}", binary.display())),
            };
            self.staged.insert(image.to_owned(), Harness { copy: validated_copy(runner, binary)?, compiled, built, evidence });
        }
        Ok(())
    }

    pub(super) fn stage_private(&mut self, runner: &Cargo, cases: &[(TestCase, Vec<String>)]) -> Result<BTreeSet<String>, String> {
        let mut exclusive = BTreeSet::new();
        if self.locks.is_empty() {
            return Ok(exclusive);
        }
        let last = cases.iter().rev().find(|(case, _)| matches!(case.kind, TestKind::Cargo { .. }));
        for (dir, last_use) in &mut self.locks {
            let products = self.files.iter().any(|(path, (_, p))| p.program.is_some() && path.starts_with(dir));
            if products || self.candidates.keys().any(|path| path.starts_with(dir)) {
                *last_use = last.map(|(case, _)| case.id.clone());
            }
        }
        let builds = runner.builds.lock().unwrap_or_else(|e| e.into_inner());
        let mut docs = BTreeMap::new();
        let mut nested = BTreeMap::new();
        for (case, _) in cases {
            let TestKind::Cargo { root, kind, target, .. } = &case.kind else { continue };
            let Some(Ok(build)) = builds.get(root) else { continue };
            if build.is_off(kind, target) {
                continue;
            }
            if runner.parallel.load(std::sync::atomic::Ordering::Relaxed) && kind != "doc" {
                let binary = build.binary(root, kind, target)?;
                if *nested.entry(binary).or_insert_with(|| {
                    match std::fs::read_to_string(binary.with_extension("d")) {
                        Ok(info) => info.lines().any(|line| line.starts_with("# env-dep:CARGO=")),
                        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
                    }
                }) {
                    exclusive.insert(case.id.clone());
                }
            }
            let dir = cargo_path(&build.target_dir, canonical)?;
            if self.locks.get(&dir).is_some_and(Option::is_some) {
                continue;
            }
            if kind == "doc" {
                docs.insert(dir, case.id.clone());
            } else {
                let binary = build.binary(root, kind, target)?;
                self.stage(runner, build, binary, &cargo_path(binary, canonical)?)?;
            }
        }
        self.locks.retain(|dir, last_use| {
            *last_use = last_use.take().or_else(|| docs.remove(dir));
            last_use.is_some()
        });
        Ok(exclusive)
    }

    pub(super) fn launch(&mut self, runner: &Cargo, build: &CargoBuild, case: &TestCase, rows: &mut Vec<Row>, built: &mut Vec<Row>)
        -> Result<PathBuf, RunError> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { unreachable!() };
        if build.is_off(kind, target) {
            return Err(RunError::from(Ending::Gone { message: format!(
                "dropped {}: the required features of {root}'s {kind} target {target} are off by default, so it is not a test target of the run; nothing runs or is stored for it",
                case.id,
            ) }));
        }
        let binary = build.binary(root, kind, target)?;
        let missing = || Self::build_output_missing(binary, &build.target_dir);
        let image = cargo_path(binary, canonical)?;
        if !self.files.contains_key(&image) {
            return Err(missing());
        }
        self.stage(runner, build, binary, &image)?;
        let staged = self.staged.get(&image).ok_or_else(missing)?;
        let inputs = self.harness(runner, binary)?;
        if build.unknown.is_some() || staged.compiled.is_none() || inputs.is_none() {
            self.unknown.insert(case.id.clone(), binary.display().to_string());
        } else {
            self.unknown.remove(&case.id);
        }
        built.extend(inputs.unwrap_or_default());
        built.extend(staged.compiled.iter().flatten().cloned());
        if let Some(file) = staged.changed_since(runner.ctx.evaluator) {
            let why = format!("{file} changed after {} was built. Prove again when nothing is editing the tree.", case.id);
            let inputs = rows.iter().chain(built.iter()).map(|r| runner.ctx.evaluator.now(&r.kind, &r.name)).collect();
            return Err(RunError::from(Ending::Pending {
                message: why, fault: None, tracer_fault: false, unkept: Some(cjin_runner::Unkept::Changed(file.to_string())), retry_on_change: Some(inputs),
                reads: Vec::new(),
            }));
        }
        let copy = staged.copy.clone();
        self.copy(binary, &copy)?;
        Ok(copy)
    }
}

#[cfg(test)]
#[path = "harness_tests.rs"]
mod tests;
