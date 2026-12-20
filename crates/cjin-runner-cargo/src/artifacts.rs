#[path = "unknown_program.rs"]
mod unknown_program;
use super::{producer_error::ProducerError, products::Producer, snapshot::{resolved, stamp, Stamp}, Cargo};
use cjin_execution::TraceInputs;
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, sync::atomic::Ordering};
#[derive(Default)]
pub(super) struct Artifacts {
    pub(super) unknown: BTreeMap<String, String>,
    pub(super) staged: BTreeMap<PathBuf, super::harness::Harness>,
    pub(super) locks: BTreeMap<PathBuf, super::target_lock::TargetLock>,
    pub(super) candidates: BTreeMap<PathBuf, String>,
    pub(super) targets: BTreeSet<PathBuf>,
    pub(super) files: BTreeMap<PathBuf, (Stamp, Producer)>,
}

fn append(slot: &mut Option<String>, reason: String) {
    if let Some(prior) = slot {
        if prior.len() < 2500 { prior.push_str(&format!("\n{reason}")); }
    } else {
        *slot = Some(reason);
    }
}

impl Artifacts {
    pub(super) fn add(&mut self, path: &Path, producer: Producer) {
        if let Ok(file) = path.canonicalize() {
            if let Some(before) = stamp(&file) {
                self.files.insert(file, (before, producer));
            }
        }
    }

    pub(super) fn harness(&self, runner: &Cargo, binary: &Path) -> Result<Option<Vec<cjin_rows::Row>>, String> {
        let Some((stamp, producer)) = self.files.get(&resolved(binary)) else {
            return Ok(None);
        };
        let mut rows = match producer.stored(runner, &stamp.hash)? {
            Some(rows) => rows,
            None if runner.reads.is_some() => return Ok(None),
            None => Vec::new(),
        };
        rows.extend(producer.linked.iter().cloned());
        Ok(Some(rows))
    }

    pub(super) fn links(&self, binary: &Path) -> Option<BTreeSet<String>> {
        self.files.get(&resolved(binary)).and_then(|(_, producer)| producer.links.clone())
    }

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

    pub(super) fn register(&self, runner: &Cargo, cases: &[&super::TestCase], launched: &Path, trace: TraceInputs<'_>,
        learned: &mut BTreeSet<String>) {
        let id = &cases[0].id;
        let unknown = |program: &str| {
            let ids = cases.iter().map(|case| case.id.as_str()).collect::<Vec<_>>().join(", ");
            format!("{program} (inputs not known): results cover every tracked file for {ids}")
        };
        if let Some(program) = self.unknown.get(id) {
            trace.inputs_not_known.push(unknown(program));
        }
        let evaluator = runner.ctx.evaluator;
        evaluator.forget();
        runner.epoch.fetch_add(1, Ordering::SeqCst);
        let launched = resolved(launched);
        let copies = resolved(&runner.ctx.state.join("bin"));
        for image in unknown_program::unknown_program(
            trace.processes.values().map(|p| &p.image), evaluator.top(), runner.ctx.tracked, resolved,
            |file| evaluator.private(file) || file.starts_with(&copies),
            |file, image| self.files.contains_key(file) || self.targets.iter().any(|dir| file.starts_with(dir) || image.starts_with(dir)),
            Path::is_file,
        ) {
            trace.inputs_not_known.push(unknown(&image.to_string_lossy()));
        }
        let writes: BTreeSet<_> = trace.writes.iter().map(|p| resolved(p)).collect();
        let paths: BTreeSet<_> = trace.reads.iter().chain(trace.programs.keys()).chain(trace.writes).cloned().collect();
        for path in paths {
            if evaluator.is_output(&path, trace.created, runner.ctx.tracked) { continue; }
            let file = resolved(&path);
            let Some((before, producer)) = self.files.get(&file) else {
                let private_bin = file.starts_with(&copies) && file.is_file();
                let target = self.targets.iter().find(|dir| {
                    (file.starts_with(dir) && !evaluator.private(&file)) || (path.starts_with(dir) && !evaluator.private(&path))
                });
                if !private_bin && target.is_none() { continue; }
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
                if !writes.contains(&file) && trace.kinds.get(&path) != Some(&cjin_rows::LIST)
                    && super::absent_untracked::absent_untracked(evaluator, runner.ctx.tracked, &path)
                {
                    continue;
                }
                let users: BTreeSet<_> = trace.processes.values().filter(|p| p.paths.contains_key(&path))
                    .filter_map(|p| p.image.file_name()).collect();
                append(trace.refusal, format!("{id} reads {}, which Cargo did not attribute to a target. ({:?}, {users:?})",
                    path.display(), trace.kinds.get(&path)));
                continue;
            };
            trace.reads.remove(&path);
            trace.programs.remove(&path);
            if writes.contains(&file) {
                *trace.refusal = Some(format!("{id} opened Cargo output {} for writing.", path.display()));
            } else if !stamp(&file).is_some_and(|after| {
                &after == before || super::recopied_by_cargo::recopied_by_cargo(
                    &before.hash, &after.hash, launched == resolved(Path::new(&super::cargo())),
                    &path, trace.processes.values(),
                )
            }) {
                *trace.changed = Some(path.display().to_string());
            } else if file != launched {
                if let Some(program) = &producer.program {
                    learned.insert(program.clone());
                }
                match producer.rows(runner, &before.hash) {
                    Ok(rows) => trace.built.extend(rows.into_iter().filter(|row| {
                        let path = resolved(&evaluator.top().join(&row.name));
                        !self.targets.iter().any(|target| path.starts_with(target))
                    })),
                    Err(ProducerError::DepInfoGone(_)) if producer.program.is_some() => {
                        trace.inputs_not_known.push(unknown(&path.to_string_lossy()));
                    }
                    Err(error) => *trace.refusal = Some(format!("{id} cannot register {}: {error}", path.display())),
                }
            }
        }
    }
}
