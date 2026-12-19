use super::{compilation::{key, Compilation}, Cargo};
use super::{snapshot::resolved, build_files::{BuildFiles, combined}};
use super::kept_build_reads::kept_build_reads;
use cjin_rows::WT;
use cjin_tracer::{Process, Traced};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, time::SystemTime};

impl Cargo<'_> {
    pub(super) fn verify(&self, units: &[Compilation], trace: &Traced, started: SystemTime, meta: &Value)
        -> Result<(BTreeSet<String>, Option<super::untracked::Untracked>), String> {
        let store = self.reads.ok_or("no build store")?;
        let mut missing = BTreeSet::new();
        let mut untracked = BTreeSet::new();
        let mut refusal = None;
        let files = BuildFiles::new(meta, &trace.output, units)?;
        let mut inputs_by_unit = vec![Vec::new(); units.len()];
        let mut edges = vec![BTreeSet::new(); units.len()];
        let mut save = Vec::new();
        let mut errors = BTreeSet::new();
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
        for (index, (unit, mut kinds)) in units.iter().zip(paths).enumerate() {
            let identity = key(&unit.message);
            let prior = self.build_reads(&identity, &unit.hash)?;
            let valid = prior.as_ref().is_some_and(|rows| !rows.is_empty()
                && rows.iter().all(|r| evaluator.current(r) == r.hash));
            if unit.fresh && valid && self.unkept.lock().unwrap_or_else(|e| e.into_inner())
                .contains_key(&(identity.clone(), unit.hash.clone())) {
                for row in prior.iter().flatten().filter(|r| r.kind == WT && !self.visible.contains(&r.name)
                    && r.hash != cjin_rows::ABSENT && r.hash != cjin_rows::DIRECTORY
                    && !evaluator.declared_outside(&evaluator.top().join(&r.name))) {
                    refusal.get_or_insert_with(|| cjin_execution::untracked_read(&unit.package, &row.name));
                    untracked.insert(row.name.clone());
                }
            }
            let script = unit.message["target"]["kind"][0] == "custom-build";
            if unit.fresh && (!script || kinds.is_empty()) {
                if !valid {
                    missing.insert(unit.package.clone());
                } else {
                    inputs_by_unit[index] = prior.unwrap();
                }
                continue;
            }
            if kinds.is_empty() {
                return Err(format!("no compiler trace for {}", unit.image.display()));
            }
            kinds.retain(|p, _| !evaluator.private(p) || evaluator.declared_outside(p));
            if let Err(reason) = files.classify(index, unit, &mut kinds, &mut edges[index],
                &|p| evaluator.declared_outside(p),
                &|p| super::absent_untracked::absent_untracked(evaluator, self.ctx.tracked, p)) {
                errors.insert(reason);
                continue;
            }
            for &other in &edges[index] {
                let producer = &units[other];
                if super::compilation::product(&producer.message).is_some() && !producer.fresh {
                    return Err(format!("{} used {} during its replacement by Cargo", unit.package, producer.image.display()));
                }
            }
            let reads = kinds.keys().cloned().collect();
            let inputs = evaluator.rows_from_reads(&reads, &kinds, self.visible, &BTreeSet::new());
            let mut rows = inputs.rows;
            for path in inputs.untracked {
                refusal.get_or_insert_with(|| cjin_execution::untracked_read(&unit.package, &path));
                rows.push(evaluator.now(WT, &path));
                untracked.insert(path);
            }
            if let Some(file) = evaluator.changed_since(&rows, started) {
                return Err(format!("{file} changed during the Cargo build"));
            }
            if script && unit.fresh {
                if !valid {
                    missing.insert(unit.package.clone());
                    continue;
                }
                rows.extend(prior.unwrap());
            }
            inputs_by_unit[index] = rows;
            save.push((identity, &unit.hash, index));
        }
        if !errors.is_empty() {
            return Err(errors.into_iter().take(12).collect::<Vec<_>>().join("\n"));
        }
        if missing.is_empty() {
            for (unit, hash, index) in save {
                if let Some(rows) = kept_build_reads(index, &edges, &inputs_by_unit, &untracked) {
                    store.save_build_reads(&unit, hash, &rows)?;
                } else {
                    let rows = combined(index, &edges, &inputs_by_unit);
                    self.unkept.lock().unwrap_or_else(|e| e.into_inner()).insert((unit, hash.clone()), rows);
                }
            }
        } else {
            missing.extend(units.iter().filter(|u| !u.fresh).map(|u| u.package.clone()));
        }
        Ok((missing, refusal.map(|message| (message, untracked))))
    }
}

/// A build script runs from the executable Cargo reported. A compiler owns its unique output.
fn owner(units: &[Compilation], process: &Process) -> Option<usize> {
    let image = resolved(&process.image);
    if let Some(index) = units.iter().position(|u| u.message["target"]["kind"][0] == "custom-build" && u.image == image) {
        return Some(index);
    }
    if process.image.file_stem().is_none_or(|name| name != "rustc") {
        return None;
    }
    let candidates = || units.iter().enumerate().filter(|(_, u)| !u.fresh);
    let infos: Vec<_> = process.paths.keys().filter(|p| p.extension().is_some_and(|ext| ext == "d")).map(|p| resolved(p)).collect();
    let matches: Vec<_> = candidates().filter(|(_, u)| infos.iter().any(|p| u.owns(p))).collect();
    if matches.len() == 1 {
        return Some(matches[0].0);
    }
    // A bin may share its name with a library. Prefer the unit beside the dep-info.
    matches.into_iter().find(|(_, u)| infos.iter().any(|p| p.parent() == u.image.parent() && u.owns(p))).map(|(i, _)| i)
}
