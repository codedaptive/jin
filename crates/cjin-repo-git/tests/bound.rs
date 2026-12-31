// codechi:test zit
#![cfg(unix)]
mod common;
use common::{alive, Holder};
use cjin_repo::Repository;
use cjin_repo_git::Git;
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn git_reads_end_at_the_invocation_bound() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap().join("repo");
    let bin = dir.path().join("bin");
    let pids = dir.path().join("pids");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&bin).unwrap();
    std::fs::create_dir(&pids).unwrap();
    let real = std::process::Command::new("which").arg("git").output().unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    assert!(std::process::Command::new(&real).args(["-C", top.to_str().unwrap(), "init", "-q"]).status().unwrap().success());
    let script = format!(
        "#!/bin/sh\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    ls-files) files=1;;\n    --cached) cached=1;;\n    worktree) worktree=1;;\n  esac\ndone\nif {{ [ \"$files\" = 1 ] && [ \"$cached\" = 1 ]; }} || [ \"$worktree\" = 1 ]; then echo $$ > '{}/'$$; exec sleep 60; fi\nexec '{real}' \"$@\"\n",
        pids.display()
    );
    std::fs::write(bin.join("git"), script).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(bin.join("git"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", format!("{}:{path}", bin.display()));
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(5));
    let (send, receive) = std::sync::mpsc::channel();
    let reads: [common::Read; 3] = [
        ("files", |top| Git.files(top).map(|_| ())),
        ("left_out_files", |top| Git.left_out_files(top).map(|_| ())),
        ("live_set", |top| Git.live_set(top).map(|_| ())),
    ];
    let threads: Vec<_> = reads.into_iter().map(|(name, read)| {
        let top = top.clone();
        let send = send.clone();
        std::thread::spawn(move || { send.send((name, read(&top))).unwrap(); })
    }).collect();
    let end = Instant::now() + Duration::from_secs(15);
    while {
        let entries: Vec<_> = std::fs::read_dir(&pids).unwrap().collect();
        entries.len() != 3 || !entries.iter().all(|entry| {
            std::fs::read_to_string(entry.as_ref().unwrap().path()).is_ok_and(|pid| pid.ends_with('\n'))
        })
    } {
        assert!(Instant::now() < end, "the git reads never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    let holders: Vec<_> = std::fs::read_dir(&pids).unwrap().map(|entry| Holder(entry.unwrap().path())).collect();
    let pid_values: Vec<_> = holders.iter().map(|holder| std::fs::read_to_string(&holder.0).unwrap().trim().to_string()).collect();
    let results: Vec<_> = (0..3).map(|_| receive.recv_timeout(Duration::from_secs(10))).collect();
    let still_alive: Vec<_> = pid_values.iter().filter(|pid| alive(pid)).cloned().collect();
    drop(holders);
    for thread in threads { thread.join().unwrap(); }
    for result in results {
        let (name, result) = result.expect("git read did not finish at the invocation bound");
        let error = result.expect_err("git read succeeded past the invocation bound");
        assert!(matches!(error, RunFault::Stopped(StopKind::Bound, _)), "{name}: {error:?}");
    }
    assert!(still_alive.is_empty(), "git processes outlived the bound: {still_alive:?}");
}
