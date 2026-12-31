// codechi:test zit
#![cfg(unix)]
mod common;
use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use common::{script, stop_once_reaped, Holder};

#[test]
fn a_ting_failure_seen_before_the_stop_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let script_pid = dir.path().join("script-pid");
    let holder_pid = dir.path().join("holder-pid");
    let body = format!(
        "cat > /dev/null\nsleep 60 &\necho $! > '{}'\necho $$ > '{}.tmp'\nmv '{}.tmp' '{}'\necho boom >&2\nexit 1",
        holder_pid.display(), script_pid.display(), script_pid.display(), script_pid.display()
    );
    let program = script(dir.path(), &body);
    let stopper = stop_once_reaped(script_pid, holder_pid);
    let answer = CliTing::new(program, dir.path()).reach(&["a.rs".to_string()]);
    let stopped_before_return = cjin_runner::stop_requested();
    let pid = stopper.join().unwrap();
    let _holder = Holder(pid);
    assert!(stopped_before_return, "the stop was raised after the call returned");
    assert_eq!(answer.map(|reach| reach.complete), Err(TingError::NotReady(NotReady::Failed("exit status: 1: boom".into()))));
}
