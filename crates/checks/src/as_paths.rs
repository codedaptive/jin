//! Reads a list of paths, or of cover globs, written relative to the check file's folder.

use toml::de::DeValue;
use toml::Spanned;

use crate::as_strings::as_strings;
use crate::is_cover_glob::is_cover_glob;
use crate::is_never_covered::is_never_covered;
use crate::resolve_path::resolve_path;
use crate::value_error::ValueError;

/// The list `value` as normalised repository-relative paths, in the order written; `dir` is the file's folder.
/// `may_leave` lets a path be absolute or above the root (`outside`). With `covering` (`covers` and `also`) a path
/// in `validation/jin/` or `.jin/`, where receipts live, or one whose last component is `jin.toml`, a check file
/// already in each receipt's key, is an error. With `globs` (`covers`) an item
/// may also be a glob, resolved from `dir` exactly like a path; a glob using `**` is an error.
/// A covering list without `globs` (`also`) refuses a glob. Errors point at the item, or at the value when it is
/// not a list.
pub(crate) fn as_paths(
    value: &Spanned<DeValue<'_>>,
    field: &str,
    dir: &str,
    may_leave: bool,
    covering: bool,
    globs: bool,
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
            match refusal(word, &path, covering, globs) {
                Some((what, fix)) => Err(ValueError { at, what: what.to_string(), fix: fix.to_string() }),
                None => Ok(path),
            }
        })
        .collect()
}

/// Why a covering list refuses the item written `word` and resolved to `path`, as the error's what and fix; `None`
/// when the item is kept.
fn refusal(word: &str, path: &str, covering: bool, globs: bool) -> Option<(&'static str, &'static str)> {
    if !covering {
        return None;
    }
    if is_cover_glob(word) && !globs {
        return Some(("also takes paths, not globs", "name the path, or move the glob to covers"));
    }
    if globs && word.contains("**") {
        return Some(("a glob may not use **", "a glob covers everything under what it matches; write crates/*/src"));
    }
    is_never_covered(path).then_some(("validation/jin/, .jin/ and jin.toml are never covered", "remove this path"))
}

#[cfg(test)]
#[path = "as_paths_tests.rs"]
mod as_paths_tests;
