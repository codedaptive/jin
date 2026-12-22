// codechi:test zit
#![cfg(unix)]
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success())
}

fn python3() -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|dir| dir.join("python3")).find(|path| {
        let Ok(metadata) = std::fs::metadata(path) else { return false };
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    })
}

#[test]
fn a_held_spawn_puts_the_child_in_its_own_process_group() {
    let mut command = procio::Cmd::new("sleep");
    command.args = vec!["30".into()];
    let (mut child, mut family) = cjin_runner::held_spawn(&mut procio::command_for(&command, None, &[], false)).unwrap();
    let pid = libc::pid_t::try_from(child.id()).unwrap();
    // SAFETY: getpgid and getpgrp take only scalar arguments and read the process table.
    let (group, ours) = unsafe { (libc::getpgid(pid), libc::getpgrp()) };
    family.stop(&mut child);
    assert_eq!(group, pid, "the held child's process group is not its own pid");
    assert_ne!(group, ours, "the held child shares the test's process group");
}

#[test]
fn r87_a_stopped_run_ends_a_process_that_left_its_group() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let script = format!(
        "import os, subprocess, time\nchild = subprocess.Popen(['sleep', '60'], process_group=0)\nopen({:?}, 'w').write(str(child.pid))\ntime.sleep(60)\n",
        pid.display().to_string()
    );
    let Some(python) = python3() else {
        eprintln!("r87 skipped: no executable python3 on PATH");
        return;
    };
    let mut command = procio::Cmd::new(python);
    command.args = vec!["-c".into(), script.into()];
    let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false).stdout(std::process::Stdio::null())).unwrap();
    let status = family.wait(&mut child, Some(Instant::now() + Duration::from_secs(2))).unwrap();
    assert_eq!(status, cjin_runner::WaitEnd::Deadline, "the run was not stopped at its limit");
    let pid = std::fs::read_to_string(&pid).unwrap();
    let mut gone = false;
    for _ in 0..100 {
        if !alive(&pid) {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if !gone {
        let _ = std::process::Command::new("kill").args(["-9", pid.trim()]).status();
    }
    assert!(gone, "process {} in a group of its own outlived the stopped run", pid.trim());
}
