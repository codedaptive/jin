// codechi:test zit
use std::ffi::c_void;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

use super::hand_off_unread::hand_off_unread;
use super::sys::{ptrace, PTRACE_TRACEME};
use crate::{Cmd, Outcome, RunSpec};

#[test]
fn hand_off_unread_runs_the_child_and_counts_requested_stops() {
    let Some(row) = std::env::var_os("PROCIO_UNREAD_ROW") else {
        for row in ["traced", "untraced", "stop"] {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.args([
                "trace::linux::hand_off_unread_tests::hand_off_unread_runs_the_child_and_counts_requested_stops",
                "--exact", "--test-threads=1",
            ]).env("PROCIO_UNREAD_ROW", row);
            if row == "stop" {
                command.env("PROCIO_ROW_STOP", "1");
            } else {
                command.env_remove("PROCIO_ROW_STOP");
            }
            let output = command.output().unwrap();
            assert!(output.status.success(), "{row}: {output:?}");
            assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{row}: {output:?}");
        }
        return;
    };
    let row = row.to_str().unwrap();
    let stop = std::env::var_os("PROCIO_ROW_STOP").is_some();
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "exit 7"]);
    if row != "untraced" {
        // SAFETY: the child requests tracing of itself before exec, without accessing shared state.
        unsafe {
            command.pre_exec(|| {
                if ptrace(PTRACE_TRACEME, 0, null_mut::<c_void>(), null_mut::<c_void>()) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    let log = std::env::temp_dir().join(format!("procio-unread-{}.log", std::process::id()));
    std::fs::write(&log, []).unwrap();
    let mut spec = RunSpec::new(Cmd::new("/bin/sh"), log.clone());
    spec.limit = Some(Duration::from_secs(20));
    spec.tick = Duration::from_millis(50);
    spec.kill_grace = Duration::from_millis(200);
    spec.alive_every = None;
    let start = Instant::now();
    let mut child = command.spawn().unwrap();
    if stop {
        crate::request_stop();
    }
    let before = crate::runs_ended();
    let result = hand_off_unread(&spec, &mut child, start);
    std::fs::remove_file(log).unwrap();
    if !stop {
        assert_eq!(result.outcome, Outcome::Exited { code: 7 }, "{row}");
    }
    assert_eq!(result.ended_by_jin, stop, "{row}");
    assert_eq!(crate::runs_ended() - before, u64::from(stop), "{row}");
}

#[test]
fn detach_leaves_a_killed_child_for_watch_run() {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "exit 7"]);
    // SAFETY: the child requests tracing of itself before exec, without accessing shared state.
    unsafe {
        command.pre_exec(|| {
            if ptrace(PTRACE_TRACEME, 0, null_mut::<c_void>(), null_mut::<c_void>()) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let log = std::env::temp_dir().join(format!("procio-unread-killed-{}.log", std::process::id()));
    std::fs::write(&log, []).unwrap();
    let mut spec = RunSpec::new(Cmd::new("/bin/sh"), log.clone());
    spec.limit = Some(Duration::from_secs(20));
    spec.tick = Duration::from_millis(50);
    spec.kill_grace = Duration::from_millis(200);
    spec.alive_every = None;
    let start = Instant::now();
    let mut child = command.spawn().unwrap();
    let pid = i32::try_from(child.id()).unwrap();
    let stat = format!("/proc/{pid}/stat");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let stopped = std::fs::read_to_string(&stat).ok()
            .and_then(|text| text.rsplit_once(')').map(|(_, rest)| rest.trim_start().starts_with('t')))
            .unwrap_or(false);
        if stopped { break; }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&log);
            panic!("child did not reach its traced stop");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // SAFETY: pid identifies the unreaped child started by this test.
    assert_eq!(unsafe { super::sys::kill(pid, super::sys::SIGKILL) }, 0);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let killed = std::fs::read_to_string(&stat).ok()
            .and_then(|text| text.rsplit_once(')').map(|(_, rest)| rest.trim_start().starts_with('Z')))
            .unwrap_or(false);
        if killed { break; }
        if Instant::now() >= deadline {
            let _ = child.wait();
            let _ = std::fs::remove_file(&log);
            panic!("child did not reach its killed state");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    super::hand_off::hand_off(pid, Some(true));
    let result = crate::watch_run::watch_run(&spec, &mut child, start, &|| vec![]);
    std::fs::remove_file(log).unwrap();
    assert_eq!(result.outcome, Outcome::KilledByOther { signal: 9 });
}
