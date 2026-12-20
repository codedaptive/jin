use cjin_tracer::Process;
use std::path::Path;

pub(super) fn recopied_by_cargo<'a>(
    before: &str,
    after: &str,
    launched_cargo: bool,
    path: &Path,
    processes: impl Iterator<Item = &'a Process>,
) -> bool {
    if !launched_cargo || before != after {
        return false;
    }
    let mut found = false;
    for process in processes.filter(|p| p.paths.contains_key(path)) {
        if process.image.file_stem().and_then(|s| s.to_str()) != Some("cargo") {
            return false;
        }
        found = true;
    }
    found
}
