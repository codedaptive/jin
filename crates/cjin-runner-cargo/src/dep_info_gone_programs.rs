use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) fn dep_info_gone_programs(binaries: &BTreeMap<String, PathBuf>, exists: impl Fn(&Path) -> bool) -> Vec<&Path> {
    binaries.values().filter(|binary| !exists(&binary.with_extension("d"))).map(PathBuf::as_path).collect()
}

#[cfg(test)]
#[path = "dep_info_gone_programs_tests.rs"]
mod tests;
