use checks::{Check, Cover, RepoReader};

use super::{package_paths, ProofError};
use crate::check_cover_paths;
use crate::cover::cover_paths;

pub fn check_under(
    reader: &dyn RepoReader,
    check: &Check,
    pinning: &[String],
) -> Result<Option<Vec<String>>, ProofError> {
    Ok(match &check.cover {
        Cover::Package(_) => cover_paths(&package_paths(check, reader)?, check, pinning),
        _ => check_cover_paths(check, pinning),
    })
}
