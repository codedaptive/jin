use cjin_runner::resolved;
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) fn unit_writes(owners: &BTreeMap<u32, usize>, trace: &Traced, count: usize, top: &Path) -> Vec<Vec<String>> {
    let real = resolved(top);
    let mut writes = vec![BTreeSet::new(); count];
    for (&pid, process) in &trace.processes {
        let Some(index) = unit_of(owners, trace, pid) else { continue };
        writes[index].extend(process.writes.iter().filter_map(|path| named(&resolved(path), top, &real)));
    }
    writes.into_iter().map(|files| files.into_iter().collect()).collect()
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

fn named(path: &Path, top: &Path, real: &Path) -> Option<String> {
    let rest = path.strip_prefix(top).or_else(|_| path.strip_prefix(real)).ok()?;
    Some(rest.to_string_lossy().replace('\\', "/"))
}

#[cfg(test)]
#[path = "unit_writes_tests.rs"]
mod tests;
