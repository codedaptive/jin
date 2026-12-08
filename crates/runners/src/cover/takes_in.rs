//! `takes_in`: whether a check takes one path into its covered code.

use checks::{in_cover, Check};
use receipts::{is_covered_path, CoverRules};

use crate::run::pinning_files_for;

/// Whether `check` takes `path` into its covered code: `checks::in_cover` with the runner's pinning files and
/// `package` (what a package cover resolves to, as `covered_hash_and_package_in(folder, check)?.1` gives it), then
/// what the check's `ignore` takes out stays out unless `also` names it (`receipts::is_covered_path`). The rule
/// `covered_hash_over` hashes by.
pub fn takes_in(path: &str, check: &Check, package: &[String]) -> bool {
    in_cover(path, check, package, pinning_files_for(check.runner.as_deref()))
        && is_covered_path(path, &CoverRules { ignore: check.ignore.clone(), also: check.also.clone() })
}
