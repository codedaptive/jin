use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn token_names_holder(holder: u32, tmp: &Path, token: Option<&OsStr>) -> bool {
    let Some(path) = token.and_then(|value| Path::new(value).canonicalize().ok()) else {
        return false;
    };
    let Ok(tmp) = tmp.canonicalize() else {
        return false;
    };
    if path.parent() != Some(tmp.as_path()) || !path.is_file() {
        return false;
    }
    path.file_name().and_then(OsStr::to_str).and_then(super::run_token_pid) == Some(holder)
}
