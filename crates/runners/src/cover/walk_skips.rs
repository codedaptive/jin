//! `walk_skips`: whether the jj workspace walk leaves a path out before reading it.

use super::left_out_type::LeftOut;

/// Whether the walk skips `path` before reading it: an ignored file `@` does not hold, or, when `ignored` (inside an
/// ignored folder or one itself), a path `@` holds nothing at or under.
pub(crate) fn walk_skips(left: &LeftOut, path: &str, ignored: bool) -> bool {
    left.files.contains(path) || (ignored && !left.holds(path))
}
