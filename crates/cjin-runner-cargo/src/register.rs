use super::Artifacts;
use crate::{cargo_path, path_missing, producer_error::ProducerError, snapshot::stamp, Cargo};
use cjin_execution::TraceInputs;
use plain_path::{canonical, canonical_or_named, key_or_named};
use std::{collections::BTreeSet, path::{Path, PathBuf}};

fn append(slot: &mut Option<String>, reason: String) {
    if let Some(prior) = slot {
        if prior.len() < 2500 { prior.push_str(&format!("\n{reason}")); }
    } else {
        *slot = Some(reason);
    }
}

fn named(path: &Path, reached: &Path) -> String {
    if path == reached {
        path.display().to_string()
    } else {
        format!("{} (reaches {})", path.display(), reached.display())
    }
}

fn drop_read(reads: &mut BTreeSet<PathBuf>, failed_reads: &BTreeSet<PathBuf>, path: &Path) {
    if !failed_reads.contains(path) {
        reads.remove(path);
    }
}

impl Artifacts {
    fn refuse_failed_write(&self, id: &str, path: &Path, partial: bool, refusal: &mut Option<String>) -> bool {
        let (reached, failed) = match partial {
            true => (path.to_path_buf(), true),
            false => canonical_or_named(path, path_missing),
        };
        if failed {
            let name = named(&key_or_named(path, path_missing).0, &reached);
            append(refusal, match self.files.contains_key(&reached) {
                true => format!("{id} opened Cargo output {name} for writing."),
                false => format!("{id} writes {name}, which Cargo did not attribute to a target."),
            });
        }
        failed
    }

    pub(crate) fn write_set<'a>(writes: impl IntoIterator<Item = &'a PathBuf>, unresolved: &BTreeSet<&PathBuf>,
        canonical: impl Fn(&Path) -> PathBuf) -> BTreeSet<PathBuf> {
        writes.into_iter()
            .map(|p| if unresolved.contains(p) { p.clone() } else { canonical(p) })
            .collect()
    }

    pub(crate) fn register(&self, runner: &Cargo, cases: &[&crate::TestCase], launched: &Path, trace: TraceInputs<'_>,
        learned: &mut BTreeSet<String>) -> Result<(), cjin_runner::StepFault> {
        let id = &cases[0].id;
        let unknown = |program: &str| crate::untold_note::untold_note(&[Path::new(program)], cases);
        if let Some(program) = self.unknown.get(id) {
            trace.inputs_not_known.push(unknown(program));
        }
        runner.ctx.evaluator.forget();
        let launched = cargo_path(launched, canonical)?;
        let copies = runner.staging.get().and_then(|result| result.as_ref().ok()).map(|dir| cargo_path(dir.path(), canonical)).transpose()?;
        let unresolved: BTreeSet<_> = trace.processes.values().flat_map(|p| &p.unresolved).collect();
        let writes = Self::write_set(trace.writes, &unresolved, |path| canonical_or_named(path, path_missing).0);
        let paths: BTreeSet<_> = trace.reads.iter().chain(trace.programs.keys()).chain(trace.writes).cloned().collect();
        for path in paths {
            if trace.writes.contains(&path) && self.refuse_failed_write(id, &path, unresolved.contains(&path), trace.refusal) {
                continue;
            }
            if unresolved.contains(&path) || runner.ctx.evaluator.is_output(&path, trace.created, runner.ctx.tracked) {
                continue;
            }
            let (resolved, failed) = canonical_or_named(&path, path_missing);
            let (kept, unkeyed) = key_or_named(&path, path_missing);
            let Some((file, (before, producer))) = self.files.get_key_value(&resolved).filter(|_| !failed) else {
                let file = match trace.writes.contains(&path) {
                    true => &resolved,
                    false if !unkeyed => &kept,
                    _ => continue,
                };
                let reached = if failed { file } else { &resolved };
                let evaluator = runner.ctx.evaluator;
                let private_bin = copies.as_ref().is_some_and(|dir| reached.starts_with(dir)) && reached.is_file();
                let target = self.targets.iter().find(|dir| reached.starts_with(dir) && !evaluator.private(reached));
                let written = writes.contains(file);
                let candidate = self.candidates.get(reached).filter(|_| !written);
                if candidate.is_none() && !private_bin && target.is_none() { continue; }
                let program = trace.programs.remove(&path).is_some();
                if program || reached == file.as_path() {
                    drop_read(trace.reads, trace.failed_reads, &path);
                }
                if !program && target.is_some_and(|dir| crate::bookkeeping::bookkeeping(self, &trace, dir, &path, reached))
                    && launched == cargo_path(Path::new(&crate::cargo()), canonical)? {
                    continue;
                }
                if let Some(candidate) = candidate {
                    learned.insert(candidate.clone());
                    continue;
                }
                if !program && !written && trace.kinds.get(&path) != Some(&cjin_rows::LIST)
                    && (self.targets.contains(reached) || self.bundle_probe(reached)) { continue; }
                if !written && crate::unreadable_read::unreadable_read(evaluator, runner.ctx.tracked, &path,
                    trace.kinds.get(&path).copied().unwrap_or(cjin_rows::WT), trace.built) { continue; }
                if !written && trace.kinds.get(&path) != Some(&cjin_rows::LIST)
                    && crate::absent_untracked::absent_untracked(evaluator, runner.ctx.tracked, &path) { continue; }
                let users: BTreeSet<_> = trace.processes.values().filter(|p| p.paths.contains_key(&path))
                    .filter_map(|p| p.image.file_name()).collect();
                append(trace.refusal, format!("{id} reads {}, which Cargo did not attribute to a target. ({:?}, {users:?})",
                    named(&kept, reached), trace.kinds.get(&path)));
                continue;
            };
            if !trace.writes.contains(&path) && writes.contains(file) && kept != *file {
                continue;
            }
            drop_read(trace.reads, trace.failed_reads, &path);
            trace.programs.remove(&path);
            if writes.contains(file) {
                *trace.refusal = Some(format!("{id} opened Cargo output {} for writing.", named(&kept, file)));
            } else if stamp(file).as_ref() != Some(before) {
                *trace.changed = Some(named(&kept, file));
            } else if file != &launched {
                if let Some(program) = &producer.program {
                    learned.insert(program.clone());
                }
                match producer.rows(runner, &before.hash) {
                    Ok(rows) => for row in rows {
                        let (path, unkeyed) = key_or_named(&runner.ctx.evaluator.top().join(&row.name), path_missing);
                        if unkeyed || !self.targets.iter().any(|target| path.starts_with(target)) {
                            trace.built.push(row);
                        }
                    },
                    Err(ProducerError::Stopped(stop)) => return Err(stop.into()),
                    Err(ProducerError::Tool(met)) => return Err(met.into()),
                    Err(ProducerError::DepInfoGone(_)) => {
                        trace.inputs_not_known.push(unknown(&named(&kept, file)));
                    }
                    Err(error) => *trace.refusal = Some(format!("{id} cannot register {}: {error}", named(&kept, file))),
                }
            }
        }
        Ok(())
    }
}
