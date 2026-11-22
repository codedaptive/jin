use std::path::Path;

use crate::signature::{read_trusted_keys, TrustedKeys};

use super::{CommitRead, ProofError};

/// The trusted keys a proof checks signatures against: `read_trusted_keys` at `trust` (`main` when `None`), read once,
/// and only when some check in `read` is marked `signed`; else `None`, so a repository with no signed check needs no
/// trusted ref. Keys that cannot be read are `ProofError::Signature`.
pub(crate) fn trusted_keys_for(
    repo: &Path,
    read: &CommitRead,
    trust: Option<&str>,
) -> Result<Option<TrustedKeys>, ProofError> {
    if !read.checks.iter().any(|check| check.check.signed) {
        return Ok(None);
    }
    Ok(Some(read_trusted_keys(repo, trust)?))
}
