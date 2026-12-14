//! Only Cargo's reported outputs and the harness copies validated by Jin have producers.
use super::{products::Producer, Cargo};
use cjin_execution::TraceInputs;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use super::snapshot::{resolved, stamp, Stamp};
#[derive(Default)]
pub(super) struct Artifacts {
    locks: BTreeMap<PathBuf, std::fs::File>,
    pub(super) candidates: BTreeMap<PathBuf, String>,
    pub(super) targets: BTreeSet<PathBuf>,
    pub(super) files: BTreeMap<PathBuf, (Stamp, Producer)>,
}

impl Artifacts {
    /// Keep the lock through discovery and every test, even between Cargo commands.
    pub(super) fn reserve(&mut self, target: &Path) -> Result<(), String> {
        std::fs::create_dir_all(target).map_err(|e| e.to_string())?;
        let dir = target.canonicalize().map_err(|e| e.to_string())?;
        if !self.locks.contains_key(&dir) {
            let lock = std::fs::File::options().create(true).truncate(false).read(true).write(true)
                .open(dir.join(".cjin-lock")).map_err(|e| e.to_string())?;
            lock.try_lock().map_err(|e| format!("cannot lock Cargo target {}: {e}", dir.display()))?;
            self.locks.insert(dir, lock);
        }
        Ok(())
    }

    /// Snapshot only the local files that this build reported.
    pub(super) fn add(&mut self, path: &Path, producer: Producer) {
        if let Ok(file) = path.canonicalize() {
            if let Some(before) = stamp(&file) {
                self.files.insert(file, (before, producer));
            }
        }
    }

    /// Include recorded compilation inputs when the harness has a traced build.
    pub(super) fn harness(&self, runner: &Cargo, binary: &Path) -> Result<Vec<cjin_rows::Row>, String> {
        let Some((stamp, producer)) = self.files.get(&resolved(binary)) else {
            return Err(format!("no Cargo output for {}", binary.display()));
        };
        let mut rows = producer.stored(runner, &stamp.hash)?.unwrap_or_default();
        rows.extend(producer.linked.iter().cloned());
        Ok(rows)
    }

    /// A validated test copy has the same producer as its original.
    pub(super) fn copy(&mut self, binary: &Path, copy: &Path) -> Result<(), String> {
        let Some((original, producer)) = self.files.get(&resolved(binary)) else {
            return Err(format!("no Cargo output for {}", binary.display()));
        };
        let file = resolved(copy);
        let Some(before) = stamp(&file).filter(|s| s.hash == original.hash) else {
            return Err(format!("{} no longer matches {}", copy.display(), binary.display()));
        };
        self.files.insert(file, (before, producer.clone()));
        Ok(())
    }

    /// Resolve outputs before the ordinary untracked, scratch and outside-file rules run.
    pub(super) fn register(&self, runner: &Cargo, id: &str, launched: &Path, trace: TraceInputs<'_>, learned: &mut BTreeSet<String>) {
        let launched = resolved(launched);
        let copies = resolved(&runner.ctx.state.join("bin"));
        let writes: BTreeSet<_> = trace.writes.iter().map(|p| resolved(p)).collect();
        let paths: BTreeSet<_> = trace.reads.iter().chain(trace.programs.keys()).chain(trace.writes).cloned().collect();
        for path in paths {
            let file = resolved(&path);
            let Some((before, producer)) = self.files.get(&file) else {
                // Jin's private state may itself live inside target. Its tool links and
                // failed bundle probes are not Cargo outputs. A real private binary still is.
                let evaluator = runner.ctx.evaluator;
                let private_bin = file.starts_with(&copies) && file.is_file();
                let target = self.targets.iter().find(|dir| {
                    (file.starts_with(dir) && !evaluator.private(&file)) || (path.starts_with(dir) && !evaluator.private(&path))
                });
                if !private_bin && target.is_none() {
                    continue;
                }
                trace.reads.remove(&path);
                let program = trace.programs.remove(&path).is_some();
                if !program && target.is_some_and(|dir| super::doctest::bookkeeping(self, &trace, &launched, dir, &path, &file)) {
                    continue;
                }
                if let Some(candidate) = self.candidates.get(&file).filter(|_| !writes.contains(&file)) {
                    learned.insert(candidate.clone());
                    continue;
                }
                if !program && !writes.contains(&file) && trace.kinds.get(&path) != Some(&cjin_rows::LIST)
                    && (self.targets.contains(&file) || self.bundle_probe(&file))
                {
                    continue;
                }
                if !program && trace.created.contains(&path) && target.is_some_and(|dir| file.starts_with(dir.join("tmp")))
                    && !cjin_execution::executable(&file)
                {
                    continue;
                }
                let users: BTreeSet<_> = trace.processes.values().filter(|p| p.paths.contains_key(&path))
                    .filter_map(|p| p.image.file_name()).collect();
                let reason = format!("{id} reads {}, which Cargo did not attribute to a target. ({:?}, {users:?})",
                    path.display(), trace.kinds.get(&path));
                if let Some(prior) = trace.refusal.as_mut() {
                    if prior.len() < 2500 { prior.push_str(&format!("\n{reason}")); }
                } else {
                    *trace.refusal = Some(reason);
                }
                continue;
            };
            trace.reads.remove(&path);
            trace.programs.remove(&path);
            if writes.contains(&file) {
                *trace.refusal = Some(format!("{id} opened Cargo output {} for writing.", path.display()));
            } else if stamp(&file).as_ref() != Some(before) {
                *trace.changed = Some(path.display().to_string());
            } else if file != launched {
                if let Some(program) = &producer.program {
                    learned.insert(program.clone());
                }
                match producer.rows(runner, &before.hash) {
                    Ok(rows) => trace.rows.extend(rows.into_iter().filter(|row| {
                        let path = resolved(&runner.ctx.evaluator.top().join(&row.name));
                        !self.targets.iter().any(|target| path.starts_with(target))
                    })),
                    Err(error) => *trace.refusal = Some(format!("{id} cannot register {}: {error}", path.display())),
                }
            }
        }
    }
}
