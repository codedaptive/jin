// codechi:test zit
#![cfg(unix)]

use std::os::fd::AsRawFd;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct ChildCleanup(Child);

impl Drop for ChildCleanup {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn owned_pipe_holders_are_cleaned_up_after_drain() {
    let dir = tempfile::tempdir().unwrap();
    let mut pids = [0u32; 2];
    for (index, merged) in [false, true].into_iter().enumerate() {
        let pidfile = dir.path().join(format!("pid{index}"));
        let mut command = procio::Cmd::new("sh");
        command.args = vec![
            "-c".into(), "sleep 30 &\necho $! > \"$1\"\necho done\nsleep 3".into(),
            "sh".into(), pidfile.as_os_str().to_owned(),
        ];
        let started = Instant::now();
        let ended = if merged {
            cjin_runner::run_bounded_merged(&command)
        } else {
            cjin_runner::run_bounded(&command)
        };
        let elapsed = started.elapsed();
        let pid: u32 = std::fs::read_to_string(pidfile).unwrap().trim().parse().unwrap();
        pids[index] = pid;
        let until = Instant::now() + Duration::from_secs(2);
        while !procio::stale(pid, u128::MAX) {
            assert!(Instant::now() < until, "merged={merged}: owned holder survived after drain");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(elapsed < Duration::from_secs(10), "merged={merged}: waited {elapsed:?}");
        let ended = ended.unwrap();
        assert!(ended.status.is_some_and(|s| s.success()), "merged={merged}");
        assert_eq!(ended.stdout.trim(), "done", "merged={merged}");
        assert!(ended.held, "merged={merged}");
    }
    let mut plain = procio::Cmd::new("sh");
    plain.args = vec!["-c".into(), "echo plain".into()];
    let plain = cjin_runner::run_bounded(&plain);
    let held_line = cjin_runner::take_held_open_line();
    let empty_line = cjin_runner::take_held_open_line();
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

#[test]
fn unowned_pipe_holder_survives_drain() {
    let (reader, writer) = std::io::pipe().unwrap();
    let id = procio::pipe_id(reader.as_raw_fd());
    let mut holder = ChildCleanup(Command::new("sleep").arg("30").stdout(writer.try_clone().unwrap()).spawn().unwrap());
    let (mut child, mut family) = cjin_runner::held_spawn(
        Command::new("sh").args(["-c", "echo unowned"]).stdout(writer).stderr(Stdio::null()),
    ).unwrap();
    let pipes = cjin_runner::Pipes::merged(reader, id);
    let status = family.wait(&mut child, Some(Instant::now() + Duration::from_secs(10))).unwrap();
    let drained = pipes.drain();
    let unowned_alive = holder.0.try_wait().unwrap().is_none();
    drop(holder);
    drop(family);
    assert!(matches!(status, cjin_runner::WaitEnd::Exited(status) if status.success()));
    assert_eq!(String::from_utf8(drained.stdout).unwrap().trim(), "unowned");
    assert!(drained.held);
    assert!(unowned_alive, "unowned holder was stopped");
}
