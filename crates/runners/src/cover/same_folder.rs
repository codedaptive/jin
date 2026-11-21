//! `same_folder`: whether two canonical paths name the same folder.

use std::path::Path;

/// Whether the canonical paths `a` and `b` are equal, ignoring case (Unicode lowercasing). It is used to ask whether
/// git's top of a folder is that folder. That top is the folder itself or one of its ancestors, and an ancestor is a
/// strict prefix of the folder, so it is shorter and no case-insensitive match can mistake it for the folder; while
/// on a case-insensitive file system git may spell the top in another case than the folder was found in. A path
/// that is not UTF-8 has no case to fold and is compared exactly.
pub(crate) fn same_folder(a: &Path, b: &Path) -> bool {
    match (a.to_str(), b.to_str()) {
        (Some(a), Some(b)) => a.to_lowercase() == b.to_lowercase(),
        _ => a == b,
    }
}
