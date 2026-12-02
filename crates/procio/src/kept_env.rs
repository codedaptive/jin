//! `kept_env`: the inherited variables a clean run keeps.

use std::ffi::OsString;

/// The pairs of `inherited` whose name is on `keep`, in `inherited`'s order. A name on `keep` that is not
/// inherited is simply absent: the program does not get it as an empty variable.
///
/// With `fold_case`, names match ignoring ASCII case, because Windows variable names are case-insensitive: the
/// inherited name may be `Path` while the keep list says `PATH`. The inherited spelling is the one kept. Without
/// it, names match exactly, as on unix, where `PATH` and `Path` are two variables.
pub(crate) fn kept_env(
    keep: &[OsString],
    inherited: impl IntoIterator<Item = (OsString, OsString)>,
    fold_case: bool,
) -> Vec<(OsString, OsString)> {
    inherited
        .into_iter()
        .filter(|(name, _)| {
            keep.iter().any(|kept| if fold_case { kept.eq_ignore_ascii_case(name) } else { kept == name })
        })
        .collect()
}
