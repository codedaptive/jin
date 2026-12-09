use checks::Check;

use super::CheckRules;

/// What `check` asks of its receipts (spec s4): its `platforms` as declared; `fresh` as checks reads it, which
/// is true when the file says so and always for a `measure`, false when the file does not say; and its `flaky_ok`,
/// false when the file does not say.
pub fn check_rules_of(check: &Check) -> CheckRules {
    CheckRules { platforms: check.platforms.clone(), fresh: check.fresh == Some(true), flaky_ok: check.flaky_ok }
}
