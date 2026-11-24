//! `cover_check`: a test-only check with only its cover and runner set.

use checks::{Check, Cover, Kind};

/// A test check covering `cover`, run by `runner`, with no `also`, `starts`, `ignore` or results file.
pub(crate) fn cover_check(cover: Cover, runner: Option<&str>) -> Check {
    let mut check = Check::new("example".into(), "tensile.toml".into(), vec!["true".into()], Kind::Test, cover);
    check.runner = runner.map(str::to_owned);
    check
}
