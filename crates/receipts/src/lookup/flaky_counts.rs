use super::{CheckRules, Narrowing};

/// Whether a `flaky` verdict counts as proven for this check (spec s9, s12): the check sets `flaky_ok`, or the
/// caller asks with `--flaky-ok`.
pub fn flaky_counts(rules: &CheckRules, narrowing: &Narrowing) -> bool {
    rules.flaky_ok || narrowing.flaky_ok
}
