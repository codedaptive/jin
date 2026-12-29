// codechi:test zit
#![cfg(windows)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const HELPER: [&str; 4] = ["--exact", "pipe_helper", "--ignored", "--nocapture"];

struct ChildCleanup(Child);

impl Drop for ChildCleanup {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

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
            std::thread::sleep(Duration::from_secs(3));
        }
        Ok("plain") => println!("\nunowned"),
        Ok("sleeper") => std::thread::sleep(Duration::from_secs(30)),
        other => panic!("unexpected helper mode: {other:?}"),
    }
}

#[test]
fn owned_pipe_holders_are_cleaned_up_after_drain() {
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
        let until = Instant::now() + Duration::from_secs(2);
        while !procio::stale(pid, u128::MAX) {
            assert!(Instant::now() < until, "merged={merged}: owned holder survived after drain");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(elapsed < Duration::from_secs(10), "merged={merged}: waited {elapsed:?}");
        let ended = ended.unwrap();
        assert!(ended.status.is_some_and(|s| s.success()), "merged={merged}");
        assert!(ended.stdout.lines().any(|line| line == "done"), "merged={merged}: {:?}", ended.stdout);
        assert!(ended.held, "merged={merged}");
    }
    let line = cjin_runner::take_held_open_line().unwrap();
    let empty_line = cjin_runner::take_held_open_line();
    assert!(line.contains(" exited with its output held open by "), "{line}");
    assert!(line.ends_with("; what came later was not read"), "{line}");
    assert_eq!(empty_line, None);
}

#[test]
fn unowned_pipe_holder_survives_drain() {
    let (reader, writer) = std::io::pipe().unwrap();
    let mut holder = ChildCleanup(Command::new(env::current_exe().unwrap())
        .args(HELPER).env("JIN_PIPE_HELPER", "sleeper")
        .stdout(writer.try_clone().unwrap()).stderr(Stdio::null()).spawn().unwrap());
    let (mut child, mut family) = cjin_runner::held_spawn(
        Command::new(env::current_exe().unwrap()).args(HELPER).env("JIN_PIPE_HELPER", "plain")
            .stdout(writer).stderr(Stdio::null()),
    ).unwrap();
    let pipes = cjin_runner::Pipes::merged(reader, None);
    let status = family.wait(&mut child, Some(Instant::now() + Duration::from_secs(10))).unwrap();
    let drained = pipes.drain();
    let unowned_alive = holder.0.try_wait().unwrap().is_none();
    drop(holder);
    drop(family);
    assert!(matches!(status, cjin_runner::WaitEnd::Exited(status) if status.success()));
    assert!(String::from_utf8(drained.stdout).unwrap().lines().any(|line| line == "unowned"));
    assert!(drained.held);
    assert!(unowned_alive, "unowned holder was stopped");
}
