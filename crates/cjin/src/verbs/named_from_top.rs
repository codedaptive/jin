use super::normal::normal;
use std::path::{Path, PathBuf};

pub(super) fn named_from_top(top: &Path, top_real: Option<PathBuf>, cwd: &Path, cwd_real: Option<PathBuf>, path: &str) -> Option<String> {
    let tops = [top.to_path_buf(), top_real.unwrap_or_else(|| top.to_path_buf())];
    let cwds = [cwd.to_path_buf(), cwd_real.unwrap_or_else(|| cwd.to_path_buf())];
    for cwd in &cwds {
        let full = normal(&plain_path::plain(&cwd.join(path)));
        for top in &tops {
            if let Ok(rest) = full.strip_prefix(top) {
                let parts: Vec<String> = rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                return (!parts.is_empty()).then(|| parts.join("/"));
            }
        }
    }
    None
}
