use checks::{cover_item_covers, is_never_covered};

use super::{ignore_matches, CoverRules};

/// Whether a check with `rules` covers `path`: never what no check covers (`is_never_covered`: ccjin's own folders
/// and every `jin.toml`, spec s4); otherwise covered when an `also` path covers it or no `ignore` pattern matches it.
/// It reads the path alone, so a digest map decides "covered" the same way the entries it came from do.
pub(crate) fn is_covered_path(path: &str, rules: &CoverRules) -> bool {
    !is_never_covered(path)
        && (rules.also.iter().any(|also| cover_item_covers(also.trim_end_matches('/'), path))
            || !rules.ignore.iter().any(|pattern| ignore_matches(pattern, path)))
}
