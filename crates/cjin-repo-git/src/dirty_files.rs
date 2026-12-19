use crate::{git_bytes::git_bytes, parse_status::parse_status};
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn dirty_files(top: &Path) -> Result<BTreeSet<String>, String> {
    let args = [
        "--no-optional-locks", "-c", "diff.autoRefreshIndex=false", "--no-replace-objects",
        "status", "--porcelain=v2", "-z", "--no-renames", "--untracked-files=no",
    ];
    Ok(parse_status(&git_bytes(top, &args, "changed files")?))
}
