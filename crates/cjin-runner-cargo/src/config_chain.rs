use std::path::{Path, PathBuf};

pub(super) fn config_chain(cwd: &Path, cargo_home: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for dir in cwd.ancestors() {
        paths.push(dir.join(".cargo/config.toml"));
        paths.push(dir.join(".cargo/config"));
    }
    for name in ["config.toml", "config"] {
        let path = cargo_home.join(name);
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    paths
}
