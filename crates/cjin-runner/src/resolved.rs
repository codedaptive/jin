use crate::canonical;
use std::path::{Path, PathBuf};

pub fn resolved(path: &Path) -> PathBuf {
    for parent in path.ancestors() {
        if let (Ok(real), Ok(rest)) = (canonical(parent), path.strip_prefix(parent)) {
            return if path == parent { real } else { real.join(rest) };
        }
    }
    path.to_str().map_or_else(|| path.into(), |text| PathBuf::from(procio::unverbatim(text)))
}
