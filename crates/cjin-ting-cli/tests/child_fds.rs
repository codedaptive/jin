// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use common::{alive, script};
use std::time::{Duration, Instant};

#[test]
fn inherited_pipe_is_not_held_by_a_ting_grandchild() {
    let dir = tempfile::tempdir().unwrap();
    let pidfile = dir.path().join("pid");
    let body = format!("cat > /dev/null\nsleep 30 &\necho $! > '{}'\necho '{{\"changedFiles\": [], \"affectedTests\": [], \"completeness\": {{\"complete\": true, \"reasons\": []}}}}'", pidfile.display());
    let ting = CliTing::new(script(dir.path(), &body), dir.path());
    let mut fds = [-1; 2];
    assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);

    let started = Instant::now();
    let answer = ting.reach(&["a.rs".to_string()]);
    let held = started.elapsed();
    unsafe { libc::close(fds[1]) };
    let mut pollfd = libc::pollfd { fd: fds[0], events: libc::POLLIN, revents: 0 };
    let polled = unsafe { libc::poll(&mut pollfd, 1, 3000) };
    let mut byte = 0u8;
    let eof = polled > 0 && unsafe { libc::read(fds[0], (&mut byte as *mut u8).cast(), 1) } == 0;
    unsafe { libc::close(fds[0]) };

    let pid = std::fs::read_to_string(&pidfile).ok();
    let still_alive = pid.as_deref().is_some_and(|p| alive(p.trim()));
    let stopped = pid.as_deref().and_then(|p| p.trim().parse::<libc::pid_t>().ok())
        .is_some_and(|p| unsafe { libc::kill(p, libc::SIGKILL) } == 0);
    assert!(held < procio::PIPE_GRACE + Duration::from_secs(3), "the call held Jin {held:?}");
    assert!(eof, "a ccting child held the caller's pipe open");
    assert!(answer.as_ref().is_ok_and(|r| r.complete), "reach failed: {answer:?}");
    assert!(still_alive, "the sleep process had already ended");
    assert!(stopped, "could not clean up the sleep process");
}
