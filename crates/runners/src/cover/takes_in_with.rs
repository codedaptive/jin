//! `takes_in_with`: whether a check takes one path into its covered code, given its pins and cover rules.

use checks::{in_cover, Check};
use receipts::{is_covered_path, CoverRules};

/// Whether `check` takes `path` into its covered code: `checks::in_cover` with `pins` and `package`, then what
/// `rules.ignore` takes out stays out unless `rules.also` names it (`receipts::is_covered_path`). Callers pass the
/// check's pinning files (`pinning_files_for(check.runner.as_deref())`) and its `CoverRules { ignore, also }`, built
/// once for many paths.
pub(crate) fn takes_in_with(path: &str, check: &Check, package: &[String], pins: &[&str], rules: &CoverRules) -> bool {
    in_cover(path, check, package, pins) && is_covered_path(path, rules)
}
