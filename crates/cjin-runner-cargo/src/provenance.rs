use super::{compiled_inputs::artifact_rows, unit_record::UnitRecord, unit_trace::Trace};
use std::path::Path;
use super::{kept_build_reads::kept_build_reads, units_untracked::UnitsUntracked, untracked_rows::untracked_rows};
use super::{compilation::Compilation, key::key, owner::owner, Cargo};
use super::{build_files::BuildFiles, combined::combined, held_readers_of::held_readers_of};
use cjin_rows::WT;
use cjin_tracer::Traced;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, time::SystemTime};

impl Cargo<'_> {
    pub(super) fn verify(&self, units: &[Compilation], trace: &Traced, unseen: bool, started: SystemTime, meta: &Value, workspace: &Path)
        -> Result<(BTreeSet<String>, BTreeSet<String>, UnitsUntracked), String> {
        self.reads.ok_or("no build store")?;
        let mut unobserved = BTreeSet::new();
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
            if let Some(index) = owner(units, process) {
                owners.insert(pid, index);
            }
        }
        let mut paths = vec![BTreeMap::new(); units.len()];
        for (&pid, process) in &trace.processes {
            let mut parent = pid;
            let mut seen = BTreeSet::new();
            while seen.insert(parent) {
                if let Some(&index) = owners.get(&parent) {
                    let inputs = &mut paths[index];
                    for (path, &kind) in &process.paths {
                        inputs.entry(path.clone()).and_modify(|k| {
                            if kind == WT || *k == cjin_rows::STAT { *k = kind; }
                        }).or_insert(kind);
                    }
                    if process.image.is_absolute() {
                        inputs.insert(process.image.clone(), WT);
                    }
                    break;
                }
                let Some(p) = trace.processes.get(&parent) else { break };
                parent = p.parent;
            }
        }
        let mut seen = vec![BTreeMap::new(); units.len()];
        let target = std::path::Path::new(meta["target_directory"].as_str().ok_or("missing target directory")?);
        for (index, (unit, mut kinds)) in units.iter().zip(paths).enumerate() {
            let identity = key(&unit.message, evaluator.top(), target);
            let prior = self.store.recorded(&unit.image, &identity, &unit.hash);
            let prior = prior.filter(|(rows, _)| !rows.is_empty()
                && rows.iter().all(|r| evaluator.current(r) == r.hash));
            if let Some((rows, readers)) = prior.as_ref().filter(|_| unit.fresh) {
                seen[index].extend(untracked_rows(rows, self.ctx.tracked, evaluator).into_iter()
                    .map(|name| (name.to_owned(), readers.get(name).unwrap_or(&unit.package).clone())));
                untracked[index].extend(seen[index].iter()
                    .filter(|(name, _)| ![cjin_rows::ABSENT, cjin_rows::DIRECTORY].contains(&evaluator.now(WT, name).hash.as_str()))
                    .map(|(name, reader)| (name.clone(), reader.clone())));
            }
            let script = unit.message["target"]["kind"][0] == "custom-build";
            if unit.fresh && (!script || kinds.is_empty()) {
                if let Some((rows, _)) = prior {
                    inputs_by_unit[index] = rows.to_vec();
                } else {
                    missing.insert(unit.package.clone());
                }
                continue;
            }
            if kinds.is_empty() {
                if !unseen {
                    return Err(format!("no compiler trace for {}", unit.image.display()));
                }
                if let Some(rows) = artifact_rows(&unit.message, workspace, target, evaluator, self.ctx.tracked)? {
                    self.store.record(&unit.image, UnitRecord {
                        unit: identity.clone(), artifact: unit.hash.clone(), trace: Trace::Untraced,
                        rows, readers: BTreeMap::new(),
                    })?;
                }
                unobserved.insert(identity);
                continue;
            }
            let unknown = files.classify(index, unit, &mut kinds, &mut edges[index],
                &|p| evaluator.declared_outside(p),
                &|p| super::absent_untracked::absent_untracked(evaluator, self.ctx.tracked, p));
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
                    return Err(format!("{} used {} during its replacement by Cargo", unit.package, producer.image.display()));
                }
            }
            let reads = kinds.keys().cloned().collect();
            let inputs = self.unit_reads(&reads, &kinds);
            let mut rows = inputs.rows;
            for path in inputs.untracked {
                rows.push(evaluator.now(WT, &path));
                seen[index].insert(path.clone(), unit.package.clone());
                untracked[index].insert(path, unit.package.clone());
            }
            if let Some(file) = evaluator.changed_since(&rows, started) {
                return Err(format!("{file} changed during the Cargo build"));
            }
            if script && unit.fresh {
                let Some((prior, _)) = prior else {
                    missing.insert(unit.package.clone());
                    continue;
                };
                rows.extend_from_slice(&prior);
            }
            inputs_by_unit[index] = rows;
            save.push((identity, index));
        }
        if missing.is_empty() {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).extend(gaps);
            let all = seen.iter().flat_map(BTreeMap::keys).cloned().collect();
            for (unit, index) in save {
                let (rows, readers) = match kept_build_reads(index, &edges, &inputs_by_unit, &all) {
                    Some(rows) => (rows, BTreeMap::new()),
                    None => (combined(index, &edges, &inputs_by_unit), held_readers_of(index, &edges, &seen)),
                };
                self.store.record(&units[index].image, UnitRecord {
                    unit, artifact: units[index].hash.clone(), trace: Trace::Traced, rows, readers,
                })?;
            }
        } else {
            missing.extend(units.iter().filter(|u| !u.fresh).map(|u| u.package.clone()));
        }
        Ok((missing, unobserved, UnitsUntracked {
            manifests: units.iter().map(|u| u.message["manifest_path"].as_str().map(Into::into)
                .ok_or("missing Cargo manifest")).collect::<Result<_, _>>()?,
            edges, files: untracked,
        }))
    }
}
