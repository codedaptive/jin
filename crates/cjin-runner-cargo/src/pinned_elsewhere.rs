use std::path::Path;

pub(super) fn pinned_elsewhere(path: &Path) -> bool {
    let [(_, cargo), (_, rustup)] = super::toolchain_env(cfg!(windows), |key| std::env::var(key).ok());
    let cargo = Path::new(&cargo);
    [cargo.join("registry"), cargo.join("git"), rustup.into()].iter().any(|dir| path.starts_with(dir))
}
