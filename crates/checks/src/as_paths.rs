//! Reads a list of paths written relative to the check file's folder.

use toml::de::DeValue;
use toml::Spanned;

use crate::as_strings::as_strings;
use crate::is_never_covered::is_never_covered;
use crate::resolve_path::resolve_path;
use crate::value_error::ValueError;

/// The list `value` as normalised repository-relative paths, in the order written; `dir` is the file's folder.
/// `may_leave` lets a path be absolute or above the root (`outside`). With `covering` (`covers` and `also`) a path
/// in `validation/tensile/` or `.tensile/` is an error, since receipts live there.
/// Errors point at the item, or at the value when it is not a list.
pub(crate) fn as_paths(
    value: &Spanned<DeValue<'_>>,
    field: &str,
    dir: &str,
    may_leave: bool,
    covering: bool,
) -> Result<Vec<String>, ValueError> {
    let words = as_strings(value, field)?;
    // as_strings has checked `value` is a list, so its items line up with `words`.
    let items = value.get_ref().as_array().into_iter().flatten();
    words
        .iter()
        .zip(items)
        .map(|(word, item)| {
            let at = item.span().start;
            let path = resolve_path(dir, word, may_leave, at)?;
            if covering && is_never_covered(&path) {
                return Err(ValueError {
                    at,
                    what: "validation/tensile/ and .tensile/ are never covered".to_string(),
                    fix: "remove this path".to_string(),
                });
            }
            Ok(path)
        })
        .collect()
}
