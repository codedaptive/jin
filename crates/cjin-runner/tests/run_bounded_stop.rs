// codechi:test zit
#![cfg(unix)]

use std::time::{Duration, Instant};

#[test]
fn a_requested_stop_interrupts_the_command() {
    let start = Instant::now();
    let stop = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        cjin_runner::request_stop();
    });
    let ended = cjin_runner::run_bounded(&procio::Cmd {
        args: vec!["-c".into(), "sleep 3".into()], ..procio::Cmd::new("sh")
    }).unwrap();
    let elapsed = start.elapsed();
    stop.join().unwrap();
    let message = ended.output("x", "build-timeout").unwrap_err();
    assert_eq!(message, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Ended, cjin_runner::told_to_stop("x")).into());
    assert!(elapsed < Duration::from_secs(3), "{elapsed:?}");
}
