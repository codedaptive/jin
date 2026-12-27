use cjin_runner::resolved;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(crate) fn case_reads(
    named: &BTreeMap<String, BTreeSet<PathBuf>>,
    names: &[&str],
    top: &Path,
) -> Vec<BTreeSet<String>> {
    let top = resolved(top);
    names.iter().map(|&name| {
        let mut paths = BTreeSet::new();
        for (label, reads) in named {
            if name != label && !(name.starts_with(label) && label.len() >= 15) {
                continue;
            }
            for path in reads {
                if let Ok(local) = resolved(path).strip_prefix(&top) {
                    paths.insert(local.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        paths
    }).collect()
}
