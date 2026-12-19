use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn build_output(path: &Path, top: &Path, target: &Path, tracked: &BTreeSet<String>) -> bool {
    path.starts_with(target) || match path.strip_prefix(top) {
        Ok(rel) => cjin_rows::is_build_output(&rel.to_string_lossy().replace('\\', "/"), tracked),
        Err(_) => path.iter().any(|part| part == "target"),
    }
}

#[cfg(test)]
#[path = "build_output_tests.rs"]
mod tests;
