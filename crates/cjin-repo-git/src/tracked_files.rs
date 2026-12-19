use crate::{git_bytes::git_bytes, parse_tracked::parse_tracked, tracked::Tracked};
use std::path::Path;

pub(crate) fn tracked_files(top: &Path) -> Result<Vec<Tracked>, String> {
    let args = ["ls-files", "-z", "-s", "-t", "--cached", "--deleted"];
    parse_tracked(&git_bytes(top, &args, "tracked files")?).map_err(|e| format!("tracked files: {e}"))
}
