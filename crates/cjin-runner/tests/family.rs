// codechi:test zit
//! Ruling 87 (trial 4, item 3): a test stopped at its limit takes with it every process it started, even one that put
//! itself in a process group of its own, as SwiftPM does with swiftpm-testing-helper.
use std::time::Duration;

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success())
}

#[test]
fn r87_a_stopped_run_ends_a_process_that_left_its_group() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let script = format!(
        "import os, subprocess, time\nchild = subprocess.Popen(['sleep', '60'], process_group=0)\nopen({:?}, 'w').write(str(child.pid))\ntime.sleep(60)\n",
        pid.display().to_string()
    );
    let mut command = std::process::Command::new("/opt/homebrew/bin/python3");
    command.args(["-c", &script]).stdout(std::process::Stdio::null());
    let mut child = cjin_runner::own_group(&mut command).spawn().unwrap();
    let status = match cjin_runner::wait_watched(&mut child, Duration::from_secs(2), None).unwrap() {
        cjin_runner::Waited::Exited(status) => Some(status),
        _ => None,
    };
    assert!(status.is_none(), "the run was not stopped at its limit");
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
