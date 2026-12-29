use super::{producer_error::ProducerError, products::Producer, Cargo};
use cjin_execution::TraceInputs;
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}};
use super::snapshot::{stamp, Stamp};
use crate::cargo_path;
use plain_path::canonical;
#[derive(Default)]
pub(super) struct Artifacts {
    pub(super) unknown: BTreeMap<String, String>,
    pub(super) staged: BTreeMap<PathBuf, super::harness::Harness>,
    pub(super) locks: BTreeMap<PathBuf, Option<String>>,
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
    pub(super) fn add(&mut self, path: &Path, producer: Producer) -> Result<(), String> {
        let file = cargo_path(path, canonical)?;
        if let Some(before) = stamp(&file) {
            self.files.insert(file, (before, producer));
        }
        Ok(())
    }

    pub(super) fn harness(&self, runner: &Cargo, binary: &Path) -> Result<Option<Vec<cjin_rows::Row>>, String> {
        let Some((stamp, producer)) = self.files.get(&cargo_path(binary, canonical)?) else {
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

    pub(super) fn copy(&mut self, binary: &Path, copy: &Path) -> Result<(), String> {
        let Some((original, producer)) = self.files.get(&cargo_path(binary, canonical)?) else {
            return Err(format!("no Cargo output for {}", binary.display()));
        };
        let file = cargo_path(copy, canonical)?;
        let Some(before) = stamp(&file).filter(|s| s.hash == original.hash) else {
            return Err(format!("{} no longer matches {}", copy.display(), binary.display()));
        };
        self.files.insert(file, (before, producer.clone()));
        Ok(())
    }

    pub(super) fn register(&self, runner: &Cargo, cases: &[&super::TestCase], launched: &Path, trace: TraceInputs<'_>,
        learned: &mut BTreeSet<String>) -> Result<(), cjin_runner::StepFault> {
        let id = &cases[0].id;
        let unknown = |program: &str| super::untold_note::untold_note(&[Path::new(program)], cases);
        if let Some(program) = self.unknown.get(id) {
            trace.inputs_not_known.push(unknown(program));
        }
        runner.ctx.evaluator.forget();
        let launched = cargo_path(launched, canonical)?;
        let copies = runner.staging.get().and_then(|result| result.as_ref().ok()).map(|dir| cargo_path(dir.path(), canonical)).transpose()?;
        let writes = trace.writes.iter().map(|p| cargo_path(p, canonical)).collect::<Result<BTreeSet<_>, _>>()?;
        let paths: BTreeSet<_> = trace.reads.iter().chain(trace.programs.keys()).chain(trace.writes).cloned().collect();
        for path in paths {
            if runner.ctx.evaluator.is_output(&path, trace.created, runner.ctx.tracked) {
                continue;
            }
            let resolved = cargo_path(&path, canonical);
            let Some((file, (before, producer))) = resolved.as_ref().ok().and_then(|p| self.files.get_key_value(p)) else {
                let key;
                let file = if trace.writes.contains(&path) {
                    resolved.as_ref().map_err(Clone::clone)?
                } else {
                    key = cargo_path(&path, plain_path::key)?;
                    &key
                };
                let image = resolved.as_ref().ok().filter(|_| trace.programs.contains_key(&path));
                let reached = image.unwrap_or(file);
                let evaluator = runner.ctx.evaluator;
                let private_bin = copies.as_ref().is_some_and(|dir| reached.starts_with(dir)) && reached.is_file();
                let target = self.targets.iter().find(|dir| {
                    (reached.starts_with(dir) && !evaluator.private(reached))
                        || (image.is_none() && path.starts_with(dir) && !evaluator.private(&path))
                });
                let written = writes.contains(file);
                let candidate = self.candidates.get(reached).filter(|_| !written);
                if candidate.is_none() && !private_bin && target.is_none() { continue; }
                trace.reads.remove(&path);
                let program = trace.programs.remove(&path).is_some();
                if !program && target.is_some_and(|dir| super::bookkeeping::bookkeeping(self, &trace, dir, &path, file))
                    && launched == cargo_path(Path::new(&super::cargo()), canonical)? {
                    continue;
                }
                if let Some(candidate) = candidate {
                    learned.insert(candidate.clone());
                    continue;
                }
                if !program && !written && trace.kinds.get(&path) != Some(&cjin_rows::LIST)
                    && (self.targets.contains(file) || self.bundle_probe(file)) { continue; }
                if !written && super::unreadable_read::unreadable_read(evaluator, runner.ctx.tracked, &path,
                    trace.kinds.get(&path).copied().unwrap_or(cjin_rows::WT), trace.built) { continue; }
                if !written && trace.kinds.get(&path) != Some(&cjin_rows::LIST)
                    && super::absent_untracked::absent_untracked(evaluator, runner.ctx.tracked, &path) { continue; }
                let users: BTreeSet<_> = trace.processes.values().filter(|p| p.paths.contains_key(&path))
                    .filter_map(|p| p.image.file_name()).collect();
                append(trace.refusal, format!("{id} reads {}, which Cargo did not attribute to a target. ({:?}, {users:?})",
                    path.display(), trace.kinds.get(&path)));
                continue;
            };
            if !trace.writes.contains(&path) && writes.contains(file) && cargo_path(&path, plain_path::key)? != *file {
                continue;
            }
            trace.reads.remove(&path);
            trace.programs.remove(&path);
            if writes.contains(file) {
                *trace.refusal = Some(format!("{id} opened Cargo output {} for writing.", file.display()));
            } else if stamp(file).as_ref() != Some(before) {
                *trace.changed = Some(path.display().to_string());
            } else if file != &launched {
                if let Some(program) = &producer.program {
                    learned.insert(program.clone());
                }
                match producer.rows(runner, &before.hash) {
                    Ok(rows) => for row in rows {
                        let path = cargo_path(&runner.ctx.evaluator.top().join(&row.name), plain_path::key)?;
                        if !self.targets.iter().any(|target| path.starts_with(target)) {
                            trace.built.push(row);
                        }
                    },
                    Err(ProducerError::Stopped(stop)) => return Err(stop.into()),
                    Err(ProducerError::Tool(met)) => return Err(met.into()),
                    Err(ProducerError::DepInfoGone(_)) => {
                        trace.inputs_not_known.push(unknown(&path.to_string_lossy()));
                    }
                    Err(error) => *trace.refusal = Some(format!("{id} cannot register {}: {error}", path.display())),
                }
            }
        }
        Ok(())
    }
}
