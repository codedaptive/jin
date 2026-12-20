use std::ffi::OsString;
use std::path::Path;

pub(crate) fn built_folders(
    top: &Path, state: &Path, env: &[(String, String)], own: &dyn Fn(&str) -> Option<OsString>,
) -> Option<String> {
    let target = env.iter().rev().find(|(key, _)| key == "CARGO_TARGET_DIR")
        .map(|(_, value)| OsString::from(value))
        .or_else(|| own("CARGO_TARGET_DIR"))
        .map(|path| top.join(path));
    let mut folders = Vec::new();
    for path in [top, state].into_iter().chain(target.as_deref()) {
        let folder = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        if !folders.contains(&folder) { folders.push(folder); }
    }
    Some(std::env::join_paths(folders).ok()?.to_string_lossy().into_owned())
}
