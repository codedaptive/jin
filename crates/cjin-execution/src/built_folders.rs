use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn built_folders(
    top: &Path, state: &Path, env: &[(String, String)], own: &dyn Fn(&str) -> Option<OsString>,
) -> Result<String, PathBuf> {
    let target = env.iter().rev().find(|(key, _)| key == "CARGO_TARGET_DIR")
        .map(|(_, value)| OsString::from(value))
        .or_else(|| own("CARGO_TARGET_DIR"))
        .map(|path| top.join(path));
    let mut folders = Vec::new();
    let mut joined = OsString::new();
    for path in [top, state].into_iter().chain(target.as_deref()) {
        let folder = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        if folders.contains(&folder) { continue; }
        joined = std::env::join_paths(folders.iter().chain([&folder])).map_err(|_| folder.clone())?;
        folders.push(folder);
    }
    Ok(joined.to_string_lossy().into_owned())
}
