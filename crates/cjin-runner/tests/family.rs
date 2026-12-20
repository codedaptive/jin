// codechi:test zit
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success())
}

#[test]
fn r87_a_stopped_run_ends_a_process_that_left_its_group() {
    let Some(python) = procio::which("python3") else {
        std::io::Write::write_all(&mut std::io::stdout(), b"skip: needs python3 on PATH\n").unwrap();
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let script = format!(
        "import os, subprocess, time\nchild = subprocess.Popen(['sleep', '60'], start_new_session=True)\nopen({:?}, 'w').write(str(child.pid))\ntime.sleep(60)\n",
        pid.display().to_string()
    );
    let mut command = std::process::Command::new(python);
    command.args(["-c", &script]).stdout(std::process::Stdio::null());
    let mut child = cjin_runner::own_group(&mut command).spawn().unwrap();
    let status = cjin_runner::wait_stoppable(&mut child, Some(Instant::now() + Duration::from_secs(2))).unwrap();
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
