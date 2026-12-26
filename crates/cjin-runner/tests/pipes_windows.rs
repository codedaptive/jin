// codechi:test zit
#![cfg(windows)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const HELPER: [&str; 4] = ["--exact", "pipe_helper", "--ignored", "--nocapture"];

#[test]
#[ignore]
fn pipe_helper() {
    match env::var("JIN_PIPE_HELPER").as_deref() {
        Ok("parent") => {
            let pid_file = PathBuf::from(env::var_os("JIN_PIPE_PID").unwrap());
            let tmp = pid_file.with_extension("tmp");
            let pid = Command::new(env::current_exe().unwrap())
                .args(HELPER)
                .env("JIN_PIPE_HELPER", "sleeper")
                .spawn()
                .unwrap()
                .id();
            fs::write(&tmp, pid.to_string()).unwrap();
            fs::rename(tmp, pid_file).unwrap();
            println!("\ndone");
        }
        Ok("sleeper") => std::thread::sleep(Duration::from_secs(30)),
        other => panic!("unexpected helper mode: {other:?}"),
    }
}

#[test]
fn held_pipes_are_reported_without_stopping_the_holder() {
    let dir = tempfile::tempdir().unwrap();
    for merged in [false, true] {
        let pid_file = dir.path().join(format!("pid-{merged}"));
        let mut command = procio::Cmd::new(env::current_exe().unwrap());
        command.args = HELPER.into_iter().map(Into::into).collect();
        command.env.push(("JIN_PIPE_HELPER".into(), "parent".into()));
        command.env.push(("JIN_PIPE_PID".into(), pid_file.as_os_str().to_owned()));
        let started = Instant::now();
        let ended = if merged {
            cjin_runner::run_bounded_merged(&command)
        } else {
            cjin_runner::run_bounded(&command)
        };
        let elapsed = started.elapsed();
        let pid: u32 = fs::read_to_string(pid_file).unwrap().trim().parse().unwrap();
        let listing = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
            .output()
            .unwrap();
        let alive = listing.status.success() && String::from_utf8_lossy(&listing.stdout).contains(&format!("\"{pid}\""));
        let stopped = alive && Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output().unwrap().status.success();
        assert!(alive, "merged={merged}: holder {pid} already ended");
        assert!(stopped, "merged={merged}: could not clean up holder {pid}");
        assert!(elapsed < Duration::from_secs(10), "merged={merged}: waited {elapsed:?}");
        let ended = ended.unwrap();
        assert!(ended.status.is_some_and(|s| s.success()), "merged={merged}");
        assert!(ended.stdout.lines().any(|line| line == "done"), "merged={merged}: {:?}", ended.stdout);
        assert!(ended.held, "merged={merged}");
    }
    let line = cjin_runner::take_held_open_line().unwrap();
    assert!(line.contains(" exited with its output held open by "), "{line}");
    assert!(line.ends_with("; what came later was not read"), "{line}");
    assert_eq!(cjin_runner::take_held_open_line(), None);
}
