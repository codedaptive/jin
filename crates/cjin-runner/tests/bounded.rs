// codechi:test zit
//! Ruling 61 on an untraced command (a build, a listing): at the invocation's bound it is stopped with every process
//! it started, at once, even when one of them holds its output open.
use std::time::{Duration, Instant};

#[test]
fn r61_a_command_stopped_at_the_bound_takes_every_process_it_started_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(1));
    let started = Instant::now();
    let mut command = std::process::Command::new("sh");
    command.args(["-c", &format!("sleep 30 &\necho $! > {}\nwait", pid.display())]);
    let ended = cjin_runner::run_bounded(&mut command).unwrap();
    assert!(started.elapsed() < Duration::from_secs(10), "the command held Jin {:?} past a 1 s bound", started.elapsed());
    assert!(ended.status.is_none() && ended.bounded);
    let pid = std::fs::read_to_string(&pid).unwrap();
    let alive = || std::process::Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success());
    let mut gone = false;
    for _ in 0..100 {
        if !alive() {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(gone, "process {} that the command started outlived the bound", pid.trim());
}
