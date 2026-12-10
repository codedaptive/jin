//! asked_folder: the folder ccjin ran in, from the repository's top.
//!
//! No sibling unit test: it reads the disk (canonicalise). The ZITs integration::checks_verb_tests and
//! integration::init_verb_tests cover it.
use crate::slash_text;
use std::path::Path;

/// `folder`, the folder ccjin ran in, relative to `top` and '/'-separated (`slash_text`); "" at the top or when it is
/// not under `top`. Both are canonicalised first, as a path through a symlink (macOS's /var to /private/var) may name
/// either.
pub(super) fn asked_folder(folder: &Path, top: &Path) -> String {
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    real(folder).strip_prefix(real(top)).map_or_else(|_| String::new(), slash_text)
}
