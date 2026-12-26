// codechi:test zit
#![cfg(unix)]

use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

#[test]
fn held_pipes_are_reported_without_stopping_the_holder() {
    let dir = tempfile::tempdir().unwrap();
    let mut pids = [0u32; 2];
    let mut results = Vec::new();
    for (index, merged) in [false, true].into_iter().enumerate() {
        let pidfile = dir.path().join(format!("pid{index}"));
        let mut command = procio::Cmd::new("sh");
        command.args = vec!["-c".into(), format!("sleep 30 &\necho $! > {}\necho done", pidfile.display()).into()];
        let started = Instant::now();
        let ended = if merged {
            cjin_runner::run_bounded_merged(&command)
        } else {
            cjin_runner::run_bounded(&command)
        };
        let elapsed = started.elapsed();
        let pid = std::fs::read_to_string(pidfile).ok();
        pids[index] = pid.as_deref().unwrap().trim().parse().unwrap();
        let still_alive = pid.as_deref().is_some_and(|pid| alive(pid.trim()));
        let stopped = pid.as_deref().is_some_and(|pid| {
            std::process::Command::new("kill").arg(pid.trim()).status().is_ok_and(|s| s.success())
        });
        results.push((merged, ended, elapsed, still_alive, stopped));
    }
    let mut plain = procio::Cmd::new("sh");
    plain.args = vec!["-c".into(), "echo plain".into()];
    let plain = cjin_runner::run_bounded(&plain);
    let held_line = cjin_runner::take_held_open_line();
    let empty_line = cjin_runner::take_held_open_line();

    for (merged, ended, elapsed, still_alive, stopped) in results {
        assert!(still_alive, "merged={merged}: holder already ended");
        assert!(stopped, "merged={merged}: could not clean up holder");
        assert!(elapsed < Duration::from_secs(10), "merged={merged}: waited {elapsed:?}");
        let ended = ended.unwrap();
        assert!(ended.status.is_some_and(|s| s.success()), "merged={merged}");
        assert_eq!(ended.stdout.trim(), "done", "merged={merged}");
        assert!(ended.held, "merged={merged}");
    }
    let plain = plain.unwrap();
    assert!(plain.status.is_some_and(|s| s.success()));
    assert_eq!(plain.stdout.trim(), "plain");
    assert!(!plain.held);
    pids.sort_unstable();
    let [a, b] = pids;
    assert_eq!(held_line, Some(format!(
        "sh exited with its output held open by processes it left (sleep, pid {a}; sleep, pid {b}); what came later was not read"
    )));
    assert_eq!(empty_line, None);
}
