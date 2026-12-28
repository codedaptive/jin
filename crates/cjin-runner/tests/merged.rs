// codechi:test zit
use std::time::Instant;

#[test]
fn r61_a_merged_command_is_never_started_once_the_bound_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    cjin_runner::bound_invocation(Instant::now());
    let command = procio::Cmd::new(dir.path().join("absent-cargo"));
    let ended = cjin_runner::run_bounded_merged(&command);
    let ended = ended.unwrap_or_else(|e| panic!("the command was started past the bound: {e:?}"));
    assert!(ended.status.is_none() && ended.bounded, "the command did not end as stopped by the bound");
}
