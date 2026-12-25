// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;

#[test]
fn missing_program_returns_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let cases = [
        (dir.path().join("absent-ccting"), "sync"),
        (dir.path().join("absent-ccting"), "index"),
        ("jin-no-such-ccting-7f3a".into(), "sync"),
        ("jin-no-such-ccting-7f3a".into(), "index"),
    ];
    for (program, verb) in cases {
        let mut answer = CliTing::new(&program, dir.path()).start_verb(verb);
        if let Ok((child, family)) = &mut answer {
            family.stop(child);
        }
        assert!(matches!(answer, Err(TingError::NotFound)), "{program:?} {verb}");
    }
}

#[cfg(unix)]
#[test]
fn started_verb_descendant_does_not_hold_the_callers_pipe() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    std::fs::write(&script, "#!/bin/sh\necho $$ > \"$2/verb.pid\"\nsleep 30 &\necho $! > \"$2/sleep.pid\"\nexec sleep 30\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut fds = [-1; 2];
    assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
    let (mut child, mut family) = CliTing::new(script, dir.path()).start_verb("sync").unwrap();

    let end = Instant::now() + Duration::from_secs(5);
    let (verb_pid, sleep_pid) = loop {
        let read_pid = |name| std::fs::read_to_string(dir.path().join(name)).ok()
            .and_then(|text| text.trim().parse::<libc::pid_t>().ok());
        let pids = (read_pid("verb.pid"), read_pid("sleep.pid"));
        if pids.0.is_some() && pids.1.is_some() || Instant::now() >= end {
            break pids;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    unsafe { libc::close(fds[1]) };
    let mut pollfd = libc::pollfd { fd: fds[0], events: libc::POLLIN, revents: 0 };
    let polled = unsafe { libc::poll(&mut pollfd, 1, 3000) };
    let mut byte = 0u8;
    let eof = polled > 0 && unsafe { libc::read(fds[0], (&mut byte as *mut u8).cast(), 1) } == 0;
    unsafe { libc::close(fds[0]) };
    let descendant_alive = sleep_pid.is_some_and(|pid| unsafe { libc::kill(pid, 0) } == 0);
    let verb_running = matches!(child.try_wait(), Ok(None));
    family.stop(&mut child);
    if let Some(pid) = sleep_pid {
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }

    assert!(verb_pid.is_some() && sleep_pid.is_some(), "the pid files were not written in time");
    assert!(eof, "a started verb descendant held the caller's pipe open");
    assert!(descendant_alive, "the sleep descendant had already ended");
    assert!(verb_running, "the started verb had already exited");
}

#[cfg(unix)]
#[test]
fn started_verb_stdio_is_null() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::{Command, Stdio};

    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    std::fs::write(&script, "#!/bin/sh\ns=\nfor n in 0 1 2; do if [ /dev/fd/$n -ef /dev/null ]; then s=\"$s$n\"; fi; done\nprintf '%s\\n' \"$s\" > \"$2/null.txt\"\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let result = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "start_verb_tests::started_verb_stdio_helper"])
        .env("CJIN_STDIO_TEST_DIR", dir.path())
        .stdin(Stdio::piped())
        .output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stdout));
    assert_eq!(std::fs::read_to_string(dir.path().join("null.txt")).unwrap().trim(), "012");
}

#[cfg(unix)]
#[test]
#[ignore]
fn started_verb_stdio_helper() {
    use std::os::unix::fs::MetadataExt;

    let stdin = std::fs::metadata("/dev/fd/0").unwrap();
    let null = std::fs::metadata("/dev/null").unwrap();
    assert_ne!((stdin.dev(), stdin.ino()), (null.dev(), null.ino()));
    let dir = std::path::PathBuf::from(std::env::var_os("CJIN_STDIO_TEST_DIR").unwrap());
    let (mut child, _family) = CliTing::new(dir.join("ccting"), &dir).start_verb("sync").unwrap();
    assert!(child.wait().unwrap().success());
}
