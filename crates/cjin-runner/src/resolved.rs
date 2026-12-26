use std::path::{Path, PathBuf};

pub fn resolved(path: &Path) -> PathBuf {
    for parent in path.ancestors() {
        if let (Ok(real), Ok(rest)) = (parent.canonicalize(), path.strip_prefix(parent)) {
            return if path == parent { real } else { real.join(rest) };
        }
    }
    path.into()
}
