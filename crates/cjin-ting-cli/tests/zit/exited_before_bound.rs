// codechi:test zit
#![cfg(unix)]
use crate::common;

use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use common::{script, Holder};
use std::time::{Duration, Instant};

#[test]
fn a_ting_call_that_exited_before_the_bound_keeps_its_result_when_jin_returns_after_it() {
    let mut failures = Vec::new();
    for (name, output, expected) in [
        ("answer", "echo '{\"affectedTests\":[],\"completeness\":{\"complete\":true,\"reasons\":[]}}'\nexit 0", Ok(true)),
        ("failure", "echo boom >&2\nexit 1", Err(TingError::NotReady(NotReady::Failed("exit status: 1: boom".into())))),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("pid");
        let program = script(dir.path(), &format!("cat > /dev/null\nsleep 60 &\necho $! > {pid_file:?}\n{output}"));
        let bound = Instant::now() + Duration::from_secs(1);
        let ting = CliTing::new(program, dir.path()).with_deadline(Some(bound));
        let answer = ting.reach(&["a.rs".into()]).map(|r| r.complete);
        let after_bound = Instant::now() > bound;
        let pid = std::fs::read_to_string(&pid_file).unwrap().trim().to_string();
        let _holder = Holder(pid);
        if answer != expected || !after_bound {
            failures.push(format!("{name}: expected {expected:?}, got {answer:?}, returned after bound {after_bound}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
