use super::forget_command::forget_command;
use crate::fixture::Fixture;

pub(super) fn forget(fixture: &Fixture, repo: &std::path::Path, test: &str) -> std::process::Output {
    forget_command(fixture, repo).args([test, "--because", "flaky machine"]).output().unwrap()
}
