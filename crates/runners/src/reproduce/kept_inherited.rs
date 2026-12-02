//! `kept_inherited`: an inherited variable as a reproduced run sees it (spec s14).

use std::ffi::OsString;

/// The value `lookup` gives for `name` when `name` is on `keep`; None for a name not kept, without asking `lookup`,
/// so a version probe never reads a variable the clean run dropped.
pub(crate) fn kept_inherited(
    keep: &[OsString],
    name: &str,
    lookup: &dyn Fn(&str) -> Option<OsString>,
) -> Option<OsString> {
    keep.iter().any(|kept| kept == name).then(|| lookup(name)).flatten()
}
