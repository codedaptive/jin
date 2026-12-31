use cjin_rows::WT;
use cjin_tracer::{Process, Traced};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) fn unit_paths(owners: &BTreeMap<u32, usize>, trace: &Traced, count: usize)
    -> (Vec<BTreeMap<PathBuf, &'static str>>, Vec<BTreeSet<PathBuf>>) {
    let mut paths = vec![BTreeMap::new(); count];
    let mut unresolved = vec![BTreeSet::new(); count];
    for (&pid, process) in &trace.processes {
        let mut parent = pid;
        let mut seen = BTreeSet::new();
        while seen.insert(parent) {
            if let Some(&index) = owners.get(&parent) {
                let inputs = &mut paths[index];
                for (path, &kind) in &process.paths {
                    inputs.entry(named(process, path, &mut unresolved[index])).and_modify(|k| {
                        if kind == WT || *k == cjin_rows::STAT { *k = kind; }
                    }).or_insert(kind);
                }
                if process.image.is_absolute() {
                    inputs.insert(named(process, &process.image, &mut unresolved[index]), WT);
                }
                break;
            }
            let Some(p) = trace.processes.get(&parent) else { break };
            parent = p.parent;
        }
    }
    (paths, unresolved)
}

fn named(process: &Process, path: &Path, unresolved: &mut BTreeSet<PathBuf>) -> PathBuf {
    let (key, failed) = if process.unresolved.contains(path) {
        (path.to_path_buf(), true)
    } else {
        plain_path::key_or_named(path, crate::path_missing)
    };
    if failed {
        unresolved.insert(key.clone());
    }
    key
}

#[cfg(test)]
#[path = "unit_paths_tests.rs"]
mod tests;
