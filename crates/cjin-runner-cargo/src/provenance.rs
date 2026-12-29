use super::{kept_build_reads::kept_build_reads, units_untracked::UnitsUntracked, untracked_rows::untracked_rows};
use super::{compilation::Compilation, key::key, owner::owner, Cargo};
use super::{build_files::{BuildFiles, ReadChecks}, combined::combined, held_readers_of::held_readers_of, unit_writes::unit_writes};
use super::{listing_build::ListingBuild, read_save::ReadSave};
use cjin_rows::WT;
use cjin_runner::StepFault;
use cjin_tracer::Traced;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::Path, time::SystemTime};

impl Cargo<'_> {
    pub(super) fn verify(&self, workspace: &Path, units: &[Compilation], trace: &Traced, explained: bool, started: SystemTime,
        meta: &Value, batch: &mut ListingBuild) -> Result<(BTreeSet<String>, UnitsUntracked), StepFault> {
        let store = self.reads.ok_or_else(|| String::from("no build store"))?;
        let mut missing = BTreeSet::new();
        let mut gaps = BTreeSet::new();
        let mut untracked = vec![BTreeMap::new(); units.len()];
        let files = BuildFiles::new(meta, &trace.output, units)?;
        let mut inputs_by_unit = vec![Vec::new(); units.len()];
        let mut edges = vec![BTreeSet::new(); units.len()];
        let mut save = Vec::new();
        let evaluator = self.ctx.evaluator;
        let mut owners = BTreeMap::new();
        for (&pid, process) in &trace.processes {
            if let Some(index) = owner(units, process)? {
                owners.insert(pid, index);
            }
        }
        let writes = unit_writes(&owners, trace, units.len(), evaluator.top())?;
        let mut paths = vec![BTreeMap::new(); units.len()];
        for (&pid, process) in &trace.processes {
            let mut parent = pid;
            let mut seen = BTreeSet::new();
            while seen.insert(parent) {
                if let Some(&index) = owners.get(&parent) {
                    let inputs = &mut paths[index];
                    for (path, &kind) in &process.paths {
                        inputs.entry(crate::cargo_path(path, plain_path::key)?).and_modify(|k| {
                            if kind == WT || *k == cjin_rows::STAT { *k = kind; }
                        }).or_insert(kind);
                    }
                    if process.image.is_absolute() {
                        inputs.insert(crate::cargo_path(&process.image, plain_path::key)?, WT);
                    }
                    break;
                }
                let Some(p) = trace.processes.get(&parent) else { break };
                parent = p.parent;
            }
        }
        let mut seen = vec![BTreeMap::new(); units.len()];
        let target = Path::new(meta["target_directory"].as_str().ok_or_else(|| String::from("missing target directory"))?);
        for (index, (unit, mut kinds)) in units.iter().zip(paths).enumerate() {
            let identity = key(&unit.message, evaluator.top(), target)?;
            let prior = self.store.build_reads(store, &identity, &unit.hash);
            let prior = prior.filter(|rows| !rows.is_empty()
                && rows.iter().all(|r| super::stored_current::stored_current(evaluator, self.ctx.tracked, r)));
            if let Some(rows) = prior.as_ref().filter(|_| unit.fresh) {
                let readers = self.store.held_readers(&identity, &unit.hash).unwrap_or_default();
                seen[index].extend(untracked_rows(rows, self.ctx.tracked, evaluator).into_iter()
                    .map(|name| (name.to_owned(), readers.get(name).unwrap_or(&unit.package).clone())));
                untracked[index].extend(seen[index].iter()
                    .filter(|(name, _)| ![cjin_rows::ABSENT, cjin_rows::DIRECTORY].contains(&evaluator.now(WT, name).hash.as_str()))
                    .map(|(name, reader)| (name.clone(), reader.clone())));
            }
            let script = unit.message["target"]["kind"][0] == "custom-build";
            if unit.fresh && (!script || kinds.is_empty()) {
                if let Some(rows) = prior {
                    inputs_by_unit[index] = rows;
                } else {
                    missing.insert(unit.package.clone());
                }
                continue;
            }
            if kinds.is_empty() {
                let rows = self.untraced_inputs(&unit.image, workspace, target, explained, &mut gaps)?;
                self.built_unchanged(&rows, started, batch)?;
                inputs_by_unit[index] = rows;
                save.push((identity, &unit.hash, index));
                continue;
            }
            let mut denied = Vec::new();
            let unknown = files.classify(index, unit, &mut kinds, &mut edges[index], ReadChecks {
                declared: &|p| evaluator.declared_outside(p),
                absent: &|p| super::absent_untracked::absent_untracked(evaluator, self.ctx.tracked, p),
                unreadable: &mut |p, kind| super::unreadable_read::unreadable_read(evaluator, self.ctx.tracked, p, kind, &mut denied),
            });
            if !unknown.is_empty() {
                gaps.insert(format!(
                    "{} reads target files Cargo did not attribute: {}",
                    unit.image.display(), unknown.into_iter().collect::<Vec<_>>().join(", ")
                ));
            }
            kinds.retain(|p, _| !evaluator.private(p) || evaluator.declared_outside(p));
            for &other in &edges[index] {
                let producer = &units[other];
                if super::compilation::product(&producer.message).is_some() && !producer.fresh {
                    return Err(format!("{} used {} during its replacement by Cargo", unit.package, producer.image.display()).into());
                }
            }
            let reads = kinds.keys().cloned().collect();
            let inputs = self.unit_reads(&reads, &kinds);
            let mut rows = inputs.rows;
            rows.extend(denied);
            for path in inputs.untracked {
                rows.push(evaluator.now(WT, &path));
                seen[index].insert(path.clone(), unit.package.clone());
                untracked[index].insert(path, unit.package.clone());
            }
            self.built_unchanged(&rows, started, batch)?;
            if script && unit.fresh {
                let Some(prior) = prior else {
                    missing.insert(unit.package.clone());
                    continue;
                };
                rows.extend(prior);
            }
            inputs_by_unit[index] = rows;
            save.push((identity, &unit.hash, index));
        }
        if missing.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).extend(gaps);
            let all = seen.iter().flat_map(BTreeMap::keys).cloned().collect();
            batch.reads = save.iter().map(|(unit, hash, index)| {
                let (unit, artifact) = (unit.clone(), (*hash).clone());
                match kept_build_reads(*index, &edges, &inputs_by_unit, &all) {
                    Some(rows) => ReadSave::Kept { unit, artifact, rows },
                    None => ReadSave::Held { unit, artifact, rows: combined(*index, &edges, &inputs_by_unit),
                        readers: held_readers_of(*index, &edges, &seen) },
                }
            }).collect();
            batch.written = save.iter().map(|(unit, _, index)| (unit.clone(), writes[*index].clone())).collect();
        } else {
            missing.extend(units.iter().filter(|u| !u.fresh).map(|u| u.package.clone()));
        }
        Ok((missing, UnitsUntracked {
            manifests: units.iter().map(|u| u.message["manifest_path"].as_str().map(Into::into)
                .ok_or_else(|| String::from("missing Cargo manifest"))).collect::<Result<_, _>>()?,
            edges, files: untracked,
        }))
    }
}

#[path = "built_unchanged.rs"]
mod built_unchanged;
#[path = "untraced_inputs.rs"]
mod untraced_inputs;
