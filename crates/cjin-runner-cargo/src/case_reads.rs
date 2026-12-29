use crate::{cargo_path, path_missing};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) fn case_reads(
    named: &BTreeMap<String, BTreeSet<PathBuf>>,
    names: &[&str],
    top: &Path,
    reads: &mut BTreeSet<PathBuf>,
    failed_reads: &mut BTreeSet<PathBuf>,
    kinds: &mut BTreeMap<PathBuf, &'static str>,
) -> Result<Vec<BTreeSet<String>>, String> {
    let top = cargo_path(top, plain_path::canonical)?;
    let mut cases = vec![BTreeSet::new(); names.len()];
    for (label, paths) in named {
        let mut local = Vec::new();
        for path in paths {
            let key = read_key(path, reads, failed_reads, kinds);
            if let Ok(relative) = key.strip_prefix(&top) {
                local.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
        for (&name, case) in names.iter().zip(&mut cases) {
            if name == label || (label.len() >= 15 && name.starts_with(label)) {
                case.extend(local.iter().cloned());
            }
        }
    }
    Ok(cases)
}

fn read_key(
    path: &Path,
    reads: &mut BTreeSet<PathBuf>,
    failed_reads: &mut BTreeSet<PathBuf>,
    kinds: &mut BTreeMap<PathBuf, &'static str>,
) -> PathBuf {
    let (key, failed) = match failed_reads.get(path) {
        Some(marked) => (marked.clone(), true),
        None => plain_path::key_or_named(path, path_missing),
    };
    if !failed && !failed_reads.contains(&key) {
        return key;
    }
    if key != path {
        reads.remove(path);
        if let Some(kind) = kinds.remove(path) {
            kinds.entry(key.clone()).or_insert(kind);
        }
    }
    reads.insert(key.clone());
    failed_reads.insert(key.clone());
    key
}
