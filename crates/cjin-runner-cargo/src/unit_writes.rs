use crate::cargo_path;
use plain_path::canonical;
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) fn unit_writes(owners: &BTreeMap<u32, usize>, trace: &Traced, count: usize, top: &Path) -> Result<Vec<Vec<String>>, String> {
    let real = cargo_path(top, canonical)?;
    let mut writes = vec![BTreeSet::new(); count];
    for (&pid, process) in &trace.processes {
        let Some(index) = unit_of(owners, trace, pid) else { continue };
        for path in &process.writes {
            let written = if process.unresolved.contains(path) {
                path.clone()
            } else {
                plain_path::canonical_or_named(path, crate::path_missing).0
            };
            if let Ok(rest) = written.strip_prefix(&real) {
                writes[index].insert(rest.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(writes.into_iter().map(|files| files.into_iter().collect()).collect())
}

fn unit_of(owners: &BTreeMap<u32, usize>, trace: &Traced, pid: u32) -> Option<usize> {
    let mut parent = pid;
    let mut seen = BTreeSet::new();
    while seen.insert(parent) {
        if let Some(&index) = owners.get(&parent) {
            return Some(index);
        }
        parent = trace.processes.get(&parent)?.parent;
    }
    None
}

#[cfg(test)]
#[path = "unit_writes_tests.rs"]
mod tests;
