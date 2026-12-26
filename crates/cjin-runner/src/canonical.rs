use std::path::{Path, PathBuf};

pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    let real = path.canonicalize()?;
    Ok(match real.to_str() {
        Some(text) => PathBuf::from(procio::unverbatim(text)),
        None => real,
    })
}
