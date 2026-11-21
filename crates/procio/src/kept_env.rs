//! `kept_env`: the inherited variables a clean run keeps.

use std::ffi::OsString;

/// The pairs of `inherited` whose name is on `keep`, in `inherited`'s order. A name on `keep` that is not
/// inherited is simply absent: the program does not get it as an empty variable.
pub(crate) fn kept_env(
    keep: &[OsString],
    inherited: impl IntoIterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, OsString)> {
    inherited.into_iter().filter(|(name, _)| keep.contains(name)).collect()
}
