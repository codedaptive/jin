// codechi:test zit
#![cfg(unix)]
#[path = "commands/command_fixture.rs"]
mod command_fixture;
#[path = "commands/mixed.rs"]
mod mixed;

#[test]
fn bounded_preparation_keeps_only_the_failure() {
    cjin_runner::bound_invocation(std::time::Instant::now() + std::time::Duration::from_secs(120));
    mixed::mixed(true);
}
