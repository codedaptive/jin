// codechi:test zit
#![cfg(unix)]
mod common;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use common::{alive, script, stop_once_written, Holder};

#[test]
fn a_failed_ting_call_ending_after_the_stop_answers_the_stop() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let body = format!(
        "cat > /dev/null\nsleep 60 &\necho $! > '{}'\necho '{{\"changedFiles\": [], \"affectedTests\": []}}'\necho boom >&2\nexit 1",
        pid_file.display()
    );
    let program = script(dir.path(), &body);
    let stopper = stop_once_written(pid_file);
    let answer = CliTing::new(program, dir.path()).reach(&["a.rs".to_string()]);
    let pid = stopper.join().unwrap();
    let holder = Holder(pid.clone());
    let error = answer.expect_err("a stopped call must discard its answer");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    drop(holder);
    assert!(!alive(&pid), "the holder outlived the test");
}
