use crate::{git_records, parse_tracked::parse_tracked, read_fault, tracked::Tracked, READ_OPTIONS};
use std::path::Path;

pub(crate) fn tracked_files(top: &Path) -> Result<Vec<Tracked>, String> {
    let command = ["ls-files", "-z", "-s", "-t", "--cached", "--deleted", "--full-name", "--", ":/"];
    git_records(top, &[READ_OPTIONS.as_slice(), &command].concat())
        .and_then(|records| parse_tracked(&records))
        .map_err(|e| read_fault("tracked files", e))
}
