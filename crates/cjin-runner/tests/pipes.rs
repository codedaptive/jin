// codechi:test zit
//! Reading what an untraced command wrote is bounded once it has ended: a process it left running that holds its
//! output open never holds Jin.
use std::time::{Duration, Instant};

#[test]
fn a_process_left_holding_the_output_open_does_not_hold_jin() {
    let started = Instant::now();
    let mut command = std::process::Command::new("sh");
    command.args(["-c", "sleep 30 &\necho done"]);
    let ended = cjin_runner::run_bounded(&mut command).unwrap();
    assert!(started.elapsed() < Duration::from_secs(10), "Jin waited {:?} for a pipe a left process held", started.elapsed());
    assert!(ended.status.is_some_and(|s| s.success()));
    assert_eq!(ended.stdout.trim(), "done");
}
