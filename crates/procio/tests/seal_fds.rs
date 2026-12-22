// codechi:test zit
#![cfg(unix)]

mod common;

use std::io::Read;
use std::os::fd::AsRawFd;

use common::{shell, TempDir};
use procio::{run, Cmd};

#[test]
fn run_seals_caller_fds_from_a_detached_grandchild() {
    assert_sealed(|dir| {
        let command = Cmd {
            cwd: Some(dir.0.clone()),
            ..shell("sleep 30 </dev/null >/dev/null 2>&1 & echo $!", "")
        };
        run(&command).unwrap().stdout
    });
}

#[test]
fn refused_close_range_still_seals_the_listed_fds() {
    assert_sealed(|dir| {
        let mut command = std::process::Command::new("/bin/sh");
        command.args(["-c", "sleep 30 </dev/null >/dev/null 2>&1 & echo $!"])
            .current_dir(&dir.0)
            .stdout(std::process::Stdio::piped());
        procio::seal_fds_with(&mut command, refused, true).output().unwrap().stdout
    });
}

fn refused(_: std::ffi::c_uint, _: std::ffi::c_uint) -> std::ffi::c_int { -1 }

#[test]
fn sealing_keeps_only_child_jobserver_fds() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = TempDir::new();
    let (reader, writer) = std::io::pipe().unwrap();
    let (other, _other_writer) = std::io::pipe().unwrap();
    let fds = [reader.as_raw_fd(), writer.as_raw_fd(), other.as_raw_fd()];
    for fd in fds {
        // SAFETY: Each descriptor is owned by a live pipe for the duration of this test.
        assert_eq!(unsafe { libc::fcntl(fd, libc::F_SETFD, 0) }, 0);
    }
    let script = format!(
        "for fd in {} {} {}; do [ -e /dev/fd/$fd ] && echo $fd; done; :",
        fds[0], fds[1], fds[2]
    );
    let flags = format!("-j8 --jobserver-auth={},{}", fds[0], fds[1]);
    for (via_run, variable) in [
        (true, Some("MAKEFLAGS")),
        (true, Some("CARGO_MAKEFLAGS")),
        (true, None),
        (false, Some("MAKEFLAGS")),
        (false, Some("CARGO_MAKEFLAGS")),
        (false, None),
    ] {
        let stdout = if via_run {
            let mut command = shell(&script, "");
            command.cwd = Some(dir.0.clone());
            command.env_remove = vec!["MAKEFLAGS".into(), "CARGO_MAKEFLAGS".into()];
            if let Some(variable) = variable {
                command.env.push((variable.into(), flags.clone().into()));
            }
            let output = run(&command).unwrap();
            assert_eq!(output.code, Some(0), "via_run={via_run} variable={variable:?}");
            output.stdout
        } else {
            let mut command = std::process::Command::new("/bin/sh");
            command.args(["-c", &script]).current_dir(&dir.0)
                .env_remove("MAKEFLAGS").env_remove("CARGO_MAKEFLAGS");
            if let Some(variable) = variable {
                command.env(variable, &flags);
            }
            let output = procio::seal_fds_with(&mut command, refused, true).output().unwrap();
            assert!(output.status.success(), "via_run={via_run} variable={variable:?}");
            output.stdout
        };
        let expected = if variable.is_some() { format!("{}\n{}\n", fds[0], fds[1]) } else { String::new() };
        assert_eq!(String::from_utf8(stdout).unwrap(), expected, "via_run={via_run} variable={variable:?} fds={fds:?}");
    }
}

static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn assert_sealed(spawn: impl FnOnce(&TempDir) -> Vec<u8>) {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = TempDir::new();
    let (mut reader, writer) = std::io::pipe().unwrap();
    assert_eq!(unsafe { libc::fcntl(writer.as_raw_fd(), libc::F_SETFD, 0) }, 0);
    let flags = unsafe { libc::fcntl(reader.as_raw_fd(), libc::F_GETFL) };
    assert_ne!(flags, -1);
    assert_eq!(unsafe { libc::fcntl(reader.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) }, 0);

    let output = spawn(&dir);
    let pid: libc::pid_t = std::str::from_utf8(&output).unwrap().trim().parse().unwrap();
    drop(writer);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let result = loop {
        let result = reader.read(&mut [0; 1]);
        let waiting = matches!(&result, Err(e) if e.kind() == std::io::ErrorKind::WouldBlock);
        if !waiting || std::time::Instant::now() >= deadline {
            break result;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let killed = unsafe { libc::kill(pid, libc::SIGKILL) };

    assert_eq!(killed, 0);
    assert!(matches!(result, Ok(0)), "expected EOF, got {result:?}");
}
