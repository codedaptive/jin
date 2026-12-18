use std::path::Path;

pub(super) fn build_output(path: &Path, top: &Path, target: &Path) -> bool {
    path.starts_with(target) || path.strip_prefix(top).unwrap_or(path).iter().any(|part| part == "target")
}

#[cfg(test)]
#[path = "build_output_tests.rs"]
mod tests;
