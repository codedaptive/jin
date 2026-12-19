// codechi:test zit
//! Trial 5 item 1: a watched run is stopped, with what it started, once no test has ended for the time one test may
//! take, and runs on while tests keep ending.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn run(script: &str, quiet: Duration) -> (cjin_runner::Waited, Duration, String) {
    let mut command = Command::new("sh");
    command.args(["-c", script]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let started = Instant::now();
    let mut child = cjin_runner::own_group(&mut command).spawn().unwrap();
    let (pipes, watch) = cjin_runner::Pipes::watched(&mut child, |line| line.ends_with(" passed"));
    let waited = cjin_runner::wait_watched(&mut child, Duration::from_secs(20), Some((&watch, quiet))).unwrap();
    let took = started.elapsed();
    let (out, _) = pipes.finish();
    (waited, took, String::from_utf8_lossy(&out).into_owned())
}

#[test]
fn a_run_with_no_test_ending_for_its_quiet_limit_is_stopped_and_one_whose_tests_end_runs_on() {
    let (waited, took, out) = run("echo a passed; sleep 30", Duration::from_secs(1));
    assert_eq!(waited, cjin_runner::Waited::Quiet);
    assert!(took < Duration::from_secs(5), "{took:?}");
    assert_eq!(out.trim(), "a passed");
    let (waited, _, out) = run("for n in 1 2 3 4; do sleep 0.6; echo t$n passed; done", Duration::from_secs(1));
    assert!(matches!(waited, cjin_runner::Waited::Exited(status) if status.success()), "{waited:?}");
    assert_eq!(out.lines().count(), 4);
}
