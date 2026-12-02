use checks::Check;

use super::CoverRules;

/// The cover rules a check declares: its `ignore` patterns and its `also` paths, as the check holds them.
pub fn check_cover_rules(check: &Check) -> CoverRules {
    CoverRules { ignore: check.ignore.clone(), also: check.also.clone() }
}
