// codechi:test zit
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

#[test]
fn a_process_left_holding_the_output_open_does_not_hold_jin() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let started = Instant::now();
    let mut command = std::process::Command::new("sh");
    command.args(["-c", &format!("sleep 30 &\necho $! > {}\necho done", pid.display())]);
    let ended = cjin_runner::run_bounded(&mut command).unwrap();
    let held = started.elapsed();
    let pid = std::fs::read_to_string(&pid).unwrap();
    let still_open = alive(pid.trim());
    let stopped = std::process::Command::new("kill").arg(pid.trim()).status().unwrap();
    assert!(still_open, "process {} that held the output had already ended", pid.trim());
    assert!(stopped.success(), "could not clean up process {}", pid.trim());
    assert!(held < Duration::from_secs(10), "Jin waited {held:?} for a pipe a left process held");
    assert!(ended.status.is_some_and(|s| s.success()));
    assert_eq!(ended.stdout.trim(), "done");
}
