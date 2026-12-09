//! jj_missing: whether a folder is a jj folder whose jj cannot be run (spec s9: a missing tool is its own exit).
//!
//! No sibling unit test: it reads the disk and PATH. The ZIT integration::jj_missing_verb_tests covers it.
use std::path::Path;

/// True when `top` holds a `.jj` folder and no `jj` is found on PATH, so the folder's absent paths cannot be listed
/// for want of jj: the verbs that stop on that listing answer `SeamError::NotAvailable` jj.
pub(crate) fn jj_missing(top: &Path) -> bool {
    top.join(".jj").is_dir() && procio::which("jj").is_none()
}
