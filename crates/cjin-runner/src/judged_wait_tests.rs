// codechi:test zut
#[cfg(unix)]
#[test]
fn an_exit_seen_after_the_bound_cuts_a_build_and_keeps_an_answer() {
    use crate::{judged_wait, Judge, ScriptedWait, WaitEnd};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::{Duration, Instant};

    let passed = Instant::now().checked_sub(Duration::from_secs(1));
    assert!(passed.is_some(), "the clock has no earlier second");
    for (name, judge, raw, expected) in [
        ("an answer that succeeded", Judge::Answer, 0, (WaitEnd::Exited(ExitStatus::from_raw(0)), false)),
        ("an answer that failed", Judge::Answer, 256, (WaitEnd::Exited(ExitStatus::from_raw(256)), false)),
        ("a build that succeeded", Judge::Build, 0, (WaitEnd::Deadline, true)),
        ("a build that failed", Judge::Build, 256, (WaitEnd::Deadline, true)),
    ] {
        let mut child = ScriptedWait { answers: [Ok(Some(ExitStatus::from_raw(raw)))].into(), ..Default::default() };
        let judged = judged_wait(judge, passed, || child.wait(None, || (false, false)).0);
        assert_eq!(judged, Ok(expected), "{name}");
    }
}
