use crate::cargo_path;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) fn case_reads(
    named: &BTreeMap<String, BTreeSet<PathBuf>>,
    names: &[&str],
    top: &Path,
) -> Result<Vec<BTreeSet<String>>, String> {
    let top = cargo_path(top, plain_path::canonical)?;
    names.iter().map(|&name| {
        let mut paths = BTreeSet::new();
        for (label, reads) in named {
            if name != label && !(name.starts_with(label) && label.len() >= 15) {
                continue;
            }
            for path in reads {
                if let Ok(local) = cargo_path(path, plain_path::key)?.strip_prefix(&top) {
                    paths.insert(local.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        Ok(paths)
    }).collect()
}
