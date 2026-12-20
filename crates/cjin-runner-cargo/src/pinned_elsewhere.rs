use std::path::Path;

pub(super) fn pinned_elsewhere(path: &Path) -> bool {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let cargo = std::env::var_os("CARGO_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| home.join(".cargo"));
    let rustup = std::env::var_os("RUSTUP_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| home.join(".rustup"));
    [cargo.join("registry"), cargo.join("git"), rustup].iter().any(|dir| path.starts_with(dir))
}
