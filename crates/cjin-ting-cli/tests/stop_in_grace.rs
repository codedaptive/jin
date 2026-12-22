// codechi:test zit
#![cfg(unix)]
mod common;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use common::{alive, script, stop_once_written, Holder};
use std::time::{Duration, Instant};

#[test]
fn a_ting_answer_read_after_the_stop_is_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let body = format!(
        "exec 3<&0\nsleep 60 <&3 3<&- &\necho $! > '{}'\necho '{{\"affectedTests\":[],\"completeness\":{{\"complete\":true,\"reasons\":[]}}}}'",
        pid_file.display()
    );
    let program = script(dir.path(), &body);
    let stopper = stop_once_written(pid_file);
    let files: Vec<String> = (0..5000).map(|n| format!("src/{n:040x}.rs")).collect();
    let ting = CliTing::new(program, dir.path());
    let started = Instant::now();
    let answer = ting.reach(&files);
    let elapsed = started.elapsed();
    let pid = stopper.join().unwrap();
    let holder = Holder(pid.clone());
    let error = answer.expect_err("a stopped call must discard its answer");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    drop(holder);
    assert!(!alive(&pid), "the holder outlived the test");
    assert!(elapsed < Duration::from_secs(4), "the call took {elapsed:?}");
}
