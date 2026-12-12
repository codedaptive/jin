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
    let Some((pid, hex)) = path.file_name().and_then(OsStr::to_str).and_then(|s| s.split_once("-run-token-")) else {
        return false;
    };
    pid.parse::<u32>() == Ok(holder) && !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())
}
