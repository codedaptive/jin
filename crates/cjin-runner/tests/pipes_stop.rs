// codechi:test zit
#![cfg(unix)]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn stop_interrupts_git_input_and_skips_held_output_grace() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    assert!(Command::new("git").arg("init").arg(repo).status().unwrap().success());
    let (mut child, _family) = cjin_runner::held_spawn(
        Command::new("sh")
            .current_dir(repo)
            .args(["-c", "sleep 30 & echo $! > output_pid"])
            .stdout(Stdio::piped()),
    ).unwrap();
    assert!(child.wait().unwrap().success());
    let pipes = cjin_runner::Pipes::take(&mut child);

    let ready = repo.join("input_pid");
    let stop = std::thread::spawn(move || {
        let start = Instant::now();
        while !ready.exists() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(200));
        let stopped = Instant::now();
        cjin_runner::request_stop();
        stopped
    });
    let args = ["-c", "alias.hold=!exec 3<&0; sleep 30 <&3 >/dev/null 2>&1 & echo $! > input_pid", "hold"];
    let result = cjin_runner::git_call(repo, &args, Some(vec![0; 4 * 1024 * 1024]));
    let writer_wait = stop.join().unwrap().elapsed();
    let start = Instant::now();
    let drained = pipes.drain();
    let reader_wait = start.elapsed();
    for file in ["output_pid", "input_pid"] {
        let pid = std::fs::read_to_string(repo.join(file)).unwrap();
        assert!(Command::new("kill").arg(pid.trim()).status().unwrap().success());
    }
    assert!(drained.held);
    assert!(reader_wait < procio::PIPE_GRACE / 4, "reader waited {reader_wait:?}");
    assert!(cjin_runner::ended_by_stop(&result.unwrap_err()));
    assert!(writer_wait < procio::PIPE_GRACE / 4, "writer waited {writer_wait:?}");
}
