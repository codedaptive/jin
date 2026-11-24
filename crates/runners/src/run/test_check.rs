//! `check`: a test-only check with every field but its kind, runner and words at its plainest.

use checks::{Check, Cover, Kind};

/// A check of `kind` run by `runner` with the words `run`, declared in the top-level `tensile.toml`, with no
/// tools, env, limit, results or `broken_when`.
pub(crate) fn check(kind: Kind, runner: Option<&str>, run: &[&str]) -> Check {
    let mut check = Check::new(
        "example".into(),
        "tensile.toml".into(),
        run.iter().map(|word| (*word).into()).collect(),
        kind,
        Cover::Repository,
    );
    check.runner = runner.map(str::to_owned);
    check
}
