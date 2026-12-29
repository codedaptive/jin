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

fn version_with_descendant(python: PathBuf, pid: &std::path::Path) -> procio::Cmd {
    let script = r#"import subprocess, sys, time
descendant = """
import os, sys, time
pid_file = sys.argv[1]
with open(pid_file + '.tmp', 'w') as f: f.write(str(os.getpid()))
os.replace(pid_file + '.tmp', pid_file)
until = time.monotonic() + 60
while os.path.exists(pid_file) and time.monotonic() < until:
    time.sleep(0.05)
"""
subprocess.Popen([sys.executable, '-c', descendant, sys.argv[1]], start_new_session=True,
                 stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
print('cargo 9.8.7', flush=True)
time.sleep(3)
"#;
    let mut command = procio::Cmd::new(python);
    command.args = vec!["-c".into(), script.into(), pid.into()];
    command
}

#[test]
fn run_judged_answer_cleans_descendant_after_natural_exit() {
    let python = python3().expect("python3 is required for the descendant fixture");
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let result = cjin_runner::run_judged(&version_with_descendant(python, &pid_file), cjin_runner::Judge::Answer);
    let pid: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    let ended = result.unwrap();
    assert!(ended.status.is_some_and(|status| status.success()));
    assert_eq!(ended.stdout, "cargo 9.8.7\n");
    assert!(!ended.held);
    let until = Instant::now() + Duration::from_secs(2);
    while !procio::stale(pid, u128::MAX) {
        assert!(
            Instant::now() < until,
            "descendant {pid} outlived the version answer: start={:?}, state={:?}",
            procio::process_start_at(pid),
            std::process::Command::new("ps").args(["-o", "pid=,ppid=,stat=,comm=", "-p", &pid.to_string()]).output()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn family_wait_leaves_descendant_after_natural_exit() {
    let python = python3().expect("python3 is required for the descendant fixture");
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let command = version_with_descendant(python, &pid_file);
    let (mut child, mut family) = cjin_runner::held_spawn(
        procio::command_for(&command, None, &[], false)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()),
    ).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    while !pid_file.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    if !pid_file.exists() {
        family.stop(&mut child);
        panic!("descendant did not publish its pid");
    }
    let pid: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    let started = procio::process_start_at(pid);
    let root_alive = child.try_wait().unwrap().is_none();
    family.look(child.id());
    let result = family.wait(&mut child, Some(until));
    drop(family);
    assert!(root_alive, "root exited before the descendant could be observed");
    assert!(matches!(result, Ok(cjin_runner::WaitEnd::Exited(status)) if status.success()));
    assert!(started.is_some_and(|start| start > 0), "descendant {pid} was not live before family.wait");
    assert_eq!(procio::process_start_at(pid), started, "descendant {pid} did not survive family.wait");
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
