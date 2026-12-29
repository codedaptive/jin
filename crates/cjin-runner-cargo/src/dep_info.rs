use std::path::{Path, PathBuf};

pub(super) fn dep_info(artifact: &Path) -> Vec<PathBuf> {
    let mut candidates = vec![artifact.with_extension("d")];
    if let Some(name) = artifact.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
        candidates.push(artifact.with_file_name(format!("{name}.d")));
    }
    let Some(folder) = artifact.parent() else { return candidates };
    if folder.parent().and_then(Path::file_name).is_some_and(|n| n == "build") {
        let Ok(entries) = std::fs::read_dir(folder) else { return candidates };
        let mut found = entries.filter_map(|entry| match entry {
            Ok(e) if e.path().extension().is_some_and(|ext| ext == "d") => Some(Ok(e.path())),
            Ok(_) => None,
            Err(e) => Some(Err(e)),
        });
        if let (Some(Ok(path)), None) = (found.next(), found.next()) {
            candidates.push(path);
        }
    }
    candidates
}

#[cfg(test)]
#[path = "dep_info_tests.rs"]
mod tests;
