// codechi:test zit
#![cfg(unix)]

use cjin_runner::{cmd, judged_wait, request_stop, Judge, ScriptedWait, WaitEnd};
use std::io;
use std::path::Path;

#[test]
fn a_failed_wait_after_a_requested_stop_is_the_stop() {
    request_stop();
    for (name, judge) in [("answer", Judge::Answer), ("build", Judge::Build)] {
        let mut child = ScriptedWait {
            answers: [Err(io::Error::other("boom"))].into(),
            ..Default::default()
        };
        assert_eq!(
            judged_wait(judge, None, &cmd("x", &[], Path::new("."), &[]), || {
                child.wait(None, || (false, false)).0
            }).map(|(end, cut, fault, _)| (end, cut, fault)),
            Ok((WaitEnd::Stopped, false, None)),
            "{name}"
        );
    }
}
