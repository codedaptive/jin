// codechi:test zit
use std::time::{Duration, Instant};

#[test]
fn a_command_after_the_bound_gets_no_second_more() {
    cjin_runner::bound_invocation(Instant::now());
    let started = Instant::now();
    let mut command = std::process::Command::new("sleep");
    command.arg("5");
    let ended = cjin_runner::run_bounded(&mut command, None).unwrap();
    assert!(started.elapsed() < Duration::from_millis(500), "a command ran {:?} past the bound", started.elapsed());
    assert!(ended.status.is_none() && ended.bounded);
}
