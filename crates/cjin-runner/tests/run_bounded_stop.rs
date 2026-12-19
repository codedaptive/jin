// codechi:test zit
#![cfg(unix)]

use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn a_requested_stop_interrupts_the_command() {
    let start = Instant::now();
    let stop = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        cjin_runner::request_stop();
    });
    let ended = cjin_runner::run_bounded(Command::new("sh").args(["-c", "sleep 3"])).unwrap();
    let elapsed = start.elapsed();
    stop.join().unwrap();
    let message = ended.output("x", "build-timeout").unwrap_err();
    assert_eq!(cjin_runner::stop_kind(&message), Some(cjin_runner::StopKind::Ended));
    assert!(elapsed < Duration::from_secs(3), "{elapsed:?}");
}
