use std::path::{Path, PathBuf};

pub(super) fn pinned_dirs(windows: bool, var: impl Fn(&str) -> Option<String>) -> Result<[PathBuf; 3], String> {
    let [(_, cargo), (_, rustup)] = super::toolchain_env(windows, var);
    let cargo = Path::new(&cargo);
    let [registry, git, rustup] = [cargo.join("registry"), cargo.join("git"), rustup.into()]
        .map(|dir| crate::cargo_path(&dir, plain_path::canonical));
    Ok([registry?, git?, rustup?])
}

#[cfg(test)]
#[path = "pinned_dirs_tests.rs"]
mod tests;
