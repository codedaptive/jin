// codechi:test zit
#![cfg(unix)]
mod common;
use common::{alive, Holder};
use cjin_repo_git::git_lines;
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn a_git_answer_read_after_the_stop_is_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();
    let holder = Holder(top.join("held-pid"));
    let at = top.clone();
    let stopper = std::thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(20);
        while !at.join("held-pid").exists() {
            assert!(Instant::now() < end, "the holder pid was not written");
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(300));
        cjin_runner::request_stop();
        std::fs::write(at.join("release"), "").unwrap();
    });
    let answer = git_lines(&top, &[
        "-c", "alias.hold=!(while [ ! -f release ]; do sleep 0.05; done; echo answer) & echo $! > held-pid", "hold",
    ]);
    stopper.join().unwrap();
    let pid = std::fs::read_to_string(&holder.0).unwrap().trim().to_string();
    let error = answer.expect_err("a stopped call must discard its answer");
    assert!(matches!(error, RunFault::Stopped(StopKind::Ended, _)), "{error:?}");
    drop(holder);
    assert!(!alive(&pid), "the holder outlived the test");
}
