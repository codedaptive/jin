//! `before_and_package`: a run's covered code before it starts, and the package paths its after-run hash rereads.
//!
//! Its sibling unit tests prove the branch given both `before` and `package`, which reads nothing, and that one given
//! no package resolves it; the branches that read real files (git, manifests) are proved by tests/run_check.

use std::borrow::Cow;
use std::path::Path;

use checks::Check;

use crate::cover::{package_paths, read_covered_code, CoveredCode, EntriesReader};

/// The covered code before the run, `before` borrowed when given, else read from `repo_root` by `read_covered_code`,
/// and the package paths: `package` borrowed as given when given, with no resolution of its own, else those
/// `package_paths` resolves over the covered code's entries, read at `repo_root`. The error is the first of those two
/// to fail. The package reads go through `EntriesReader::at`, which asks the folder which paths are left out (its doc
/// says when).
pub(crate) fn before_and_package<'a>(
    check: &Check,
    repo_root: &Path,
    before: Option<&'a CoveredCode>,
    package: Option<&'a [String]>,
) -> Result<(Cow<'a, CoveredCode>, Cow<'a, [String]>), String> {
    let before = before.map_or_else(
        || read_covered_code(check, repo_root).map(Cow::Owned),
        |before| Ok(Cow::Borrowed(before)),
    )?;
    let package = match package {
        Some(package) => Cow::Borrowed(package),
        None => Cow::Owned(package_paths(&EntriesReader::at(repo_root, &before.entries), check)?),
    };
    Ok((before, package))
}
