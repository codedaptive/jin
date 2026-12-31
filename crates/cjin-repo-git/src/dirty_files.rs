use crate::{git_lines, git_records, parse_status::parse_status, read_fault, READ_OPTIONS};
use cjin_runner::RunFault;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn dirty_files(top: &Path) -> Result<BTreeSet<String>, RunFault> {
    let fault = |e| read_fault("changed files", e);
    let prefix = git_lines(top, &[READ_OPTIONS.as_slice(), &["rev-parse", "--show-prefix"]].concat())
        .map_err(fault)?;
    let command = ["status", "--porcelain=v2", "-z", "--untracked-files=all", "--", "."];
    let records = git_records(top, &[READ_OPTIONS.as_slice(), &command].concat()).map_err(fault)?;
    Ok(parse_status(&records, prefix.first().map_or("", |line| line.trim())))
}
