// The platforms with a reading; elsewhere every process reads as idle by design.
#![cfg(any(target_vendor = "apple", target_os = "linux"))]

use crate::read_child_activity::read_child_activity;
use std::process::Command;
use std::time::{Duration, Instant};

/// The pid of a child that has exited and been reaped: no process has it (until the OS reuses it, which a
/// test's few milliseconds do not reach).
fn dead_pid() -> u32 {
    let mut child = Command::new("true").spawn().expect("spawn true");
    let pid = child.id();
    child.wait().expect("wait for true");
    pid
}

#[test]
fn a_process_that_works_is_runnable_and_its_cpu_time_grows() {
    let pid = std::process::id();
    let before = read_child_activity(pid).expect("this process has a reading");
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(50) {
        std::hint::spin_loop();
    }
    let after = read_child_activity(pid).expect("this process has a reading");
    assert!(after.cpu > before.cpu, "{before:?} then {after:?}");
    // The reading is taken by a running thread of this process.
    assert!(after.runnable, "{after:?}");
}

#[test]
fn a_process_that_waits_is_not_runnable() {
    let mut child = Command::new("sleep").arg("30").spawn().expect("sleep runs");
    // Once started, sleep waits in the kernel; give it a moment to get there.
    let mut waiting = false;
    let started = Instant::now();
    while !waiting && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
        waiting = read_child_activity(child.id()).is_some_and(|a| !a.runnable);
    }
    let _ = child.kill();
    let _ = child.wait();
    assert!(waiting, "sleep never read as waiting");
}

#[test]
fn a_process_that_is_gone_has_no_reading() {
    assert_eq!(read_child_activity(dead_pid()), None);
}

#[test]
fn a_pid_beyond_the_platform_range_has_no_reading() {
    assert_eq!(read_child_activity(u32::MAX), None);
}
