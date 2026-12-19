// codechi:test zit
//! Interrupt the start record after writing it but before publishing the pid file.
use super::*;
use std::time::{Duration, Instant};

fn wait_for_start(staged: &std::path::Path) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !fs::metadata(staged).is_ok_and(|m| m.len() > 0) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Kill the spawned image before it can publish a start for its parent's launch.
pub(super) fn spawn_child() {
    let reports = reports();
    let folder = reports.parent().unwrap();
    fs::write(folder.join("delay-link"), []).unwrap();
    let mut child = Command::new(env::current_exe().unwrap()).args(HELPER_ARGS)
        .env("JIN_TRACE_HELPER_ROLE", "park").spawn().unwrap();
    let staged = folder.join(format!("starting-{}-0", child.id()));
    wait_for_start(&staged);
    child.kill().unwrap();
    assert_eq!(child.wait().unwrap().signal(), Some(9));
    assert!(fs::metadata(staged).unwrap().len() > 0);
    assert!(!reports.join(child.id().to_string()).exists());
}

/// A fork inherits its parent's report. Make the child's first staging name
/// unavailable before allowing its first hooked call, as after pid reuse.
pub(super) fn fork_child() {
    let reports = reports();
    let folder = reports.parent().unwrap();
    fs::write(folder.join("delay-link"), []).unwrap();
    let mut pipe = [-1; 2];
    // SAFETY: pipe has two slots. After fork the child only makes async-signal-safe calls.
    let pid = unsafe {
        assert_eq!(libc::pipe(pipe.as_mut_ptr()), 0);
        let pid = libc::fork();
        if pid == 0 {
            let mut byte = 0u8;
            libc::close(pipe[1]);
            libc::read(pipe[0], (&mut byte as *mut u8).cast(), 1);
            libc::access(c"/".as_ptr(), libc::F_OK);
            libc::_exit(0);
        }
        pid
    };
    assert!(pid > 1);
    let stale = folder.join(format!("starting-{pid}-0"));
    fs::write(&stale, "old").unwrap();
    // SAFETY: these are the parent's own pipe descriptors.
    unsafe {
        libc::close(pipe[0]);
        assert_eq!(libc::write(pipe[1], b"x".as_ptr().cast(), 1), 1);
        libc::close(pipe[1]);
    }
    let staged = folder.join(format!("starting-{pid}-1"));
    wait_for_start(&staged);
    let mut status = 0;
    // SAFETY: pid is the unreaped child and status is writable.
    unsafe {
        assert_eq!(libc::kill(pid, libc::SIGKILL), 0);
        assert_eq!(libc::waitpid(pid, &mut status, 0), pid);
    }
    assert_eq!(libc::WTERMSIG(status), libc::SIGKILL);
    assert_eq!(fs::read(&stale).unwrap(), b"old");
    fs::remove_file(stale).unwrap();
    assert!(fs::metadata(staged).unwrap().len() > 0);
    assert!(!reports.join(pid.to_string()).exists());
}

#[test]
fn a_kill_between_staging_and_linking_loses_the_trace() {
    for role in ["delay", "fork"] {
        let logs = TempDir::new();
        let run = run_traced(&spec(helper_cmd(role), &logs), &CleanRun::default());
        let output = fs::read_to_string(logs.path("output.log")).unwrap();
        assert_eq!(run.report.outcome, Outcome::Exited { code: 0 }, "{role}: {output}");
        assert!(run.unseen.iter().any(|u| u.program == env::current_exe().unwrap() && u.why == UnseenWhy::ReadLost));
    }
}
