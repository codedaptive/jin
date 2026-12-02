use checks::{Check, RepoReader};

use super::{PackageProblem, ProofError};
use crate::entries::EntriesError;

/// The paths `check`'s package cover stands for, read through `reader` (`checks::resolve_package_cover`). The
/// reader failing to read a `Cargo.toml` or list a folder is `ProofError::Entries`: the run could not finish. A
/// package that cannot be resolved is `ProofError::Package`, carrying the check's file, line and column and why.
pub(crate) fn package_paths(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, ProofError> {
    checks::resolve_package_cover(check, reader).map_err(|e| {
        if e.is_read_failure() {
            ProofError::Entries(EntriesError::Git(e.to_string()))
        } else {
            ProofError::Package(PackageProblem {
                file: check.file.clone(),
                line: check.line,
                col: check.col,
                why: e.to_string(),
            })
        }
    })
}
