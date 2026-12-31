// codechi:test zit
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

#[test]
fn held_pipes_are_reported_without_stopping_the_holder() {
    let dir = tempfile::tempdir().unwrap();
    let pidfile = dir.path().join("pid0");
    let mut command = std::process::Command::new("sh");
    command.args(["-c", &format!("sleep 30 &\necho $! > {}\necho done", pidfile.display())]);
    let started = Instant::now();
    let ended = cjin_runner::run_bounded(&mut command, None);
    let elapsed = started.elapsed();
    let pid = std::fs::read_to_string(pidfile).ok();
    let still_alive = pid.as_deref().is_some_and(|pid| alive(pid.trim()));
    let stopped = pid.as_deref().is_some_and(|pid| {
        std::process::Command::new("kill").arg(pid.trim()).status().is_ok_and(|s| s.success())
    });
    let mut plain = std::process::Command::new("sh");
    plain.args(["-c", "echo plain"]);
    let plain = cjin_runner::run_bounded(&mut plain, None);
    let held_line = cjin_runner::take_held_open_line();
    let empty_line = cjin_runner::take_held_open_line();

    assert!(still_alive, "holder already ended");
    assert!(stopped, "could not clean up holder");
    assert!(elapsed < Duration::from_secs(10), "waited {elapsed:?}");
    let ended = ended.unwrap();
    assert!(ended.status.is_some_and(|s| s.success()));
    assert_eq!(ended.stdout.trim(), "done");
    assert!(ended.held);
    let plain = plain.unwrap();
    assert!(plain.status.is_some_and(|s| s.success()));
    assert_eq!(plain.stdout.trim(), "plain");
    assert!(!plain.held);
    assert_eq!(held_line.as_deref(), Some("sh exited with its output held open by a process it left; what came later was not read"));
    assert_eq!(empty_line, None);
}
