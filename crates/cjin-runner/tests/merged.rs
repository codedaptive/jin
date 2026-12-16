// codechi:test zit
//! Ruling 61, k13 review: once the invocation's bound has passed, an untraced command whose output and error are read
//! as one (Cargo's doctest listing) is never started. The program here does not exist, so a command that is started
//! fails to start; one that is not ends at once as stopped by the bound.
use std::time::Instant;

#[test]
fn r61_a_merged_command_is_never_started_once_the_bound_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    cjin_runner::bound_invocation(Instant::now());
    let mut command = std::process::Command::new(dir.path().join("absent-cargo"));
    let ended = cjin_runner::run_bounded_merged(&mut command);
    let ended = ended.unwrap_or_else(|e| panic!("the command was started past the bound: {e}"));
    assert!(ended.status.is_none() && ended.bounded, "the command did not end as stopped by the bound");
}
