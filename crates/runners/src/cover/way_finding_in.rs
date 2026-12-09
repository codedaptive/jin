//! `way_finding_in`: the files a check's runner reads only to find its way, taken from one folder read.

use std::collections::BTreeSet;

use checks::Check;

use super::{EntriesReader, FolderRead};
use crate::run::reader_named;

/// The paths in `folder` that the registered runner `check.runner` names as its tool finding its way rather than
/// inputs of the tests (spec s8: a learning run does not report them), repository-relative with `/`, the form
/// `read_covered_code` gives. Empty when the check names no runner, a name no runner is registered under, or a
/// runner that names none. An error is the runner's message for a read or a manifest it could not work out.
pub fn way_finding_in(folder: &FolderRead, check: &Check) -> Result<BTreeSet<String>, String> {
    let Some(way_finding) = check
        .runner
        .as_deref()
        .and_then(reader_named)
        .and_then(|reader| reader.runner())
        .and_then(|runner| runner.way_finding)
    else {
        return Ok(BTreeSet::new());
    };
    Ok(way_finding(check, &EntriesReader::at(&folder.root, &folder.entries))?.into_iter().collect())
}
