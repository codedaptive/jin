use crate::{git_records, read_fault, READ_OPTIONS};
use std::path::Path;

pub(crate) fn untracked_files(top: &Path) -> Result<Vec<String>, String> {
    let command = ["ls-files", "-z", "-o", "--exclude-standard"];
    Ok(git_records(top, &[READ_OPTIONS.as_slice(), &command].concat())
        .map_err(|e| read_fault("untracked files", e))?
        .into_iter()
        .map(|path| path.replace('\\', "/"))
        .collect())
}
