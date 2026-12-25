// codechi:test zut
#[cfg(unix)]
#[test]
fn a_version_answer_seen_after_the_bound_is_kept() {
    use cjin_runner::{judged_wait, ScriptedWait, WaitEnd};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::{Duration, Instant};

    let passed = Instant::now().checked_sub(Duration::from_secs(1));
    assert!(passed.is_some(), "the clock has no earlier second");
    for (name, raw, expected) in [
        ("an answer that succeeded", 0, (WaitEnd::Exited(ExitStatus::from_raw(0)), false)),
        ("an answer that failed", 256, (WaitEnd::Exited(ExitStatus::from_raw(256)), false)),
    ] {
        let mut child = ScriptedWait { answers: [Ok(Some(ExitStatus::from_raw(raw)))].into(), ..Default::default() };
        let judged = judged_wait(super::QUESTION_JUDGE, passed, || child.wait(None, || (false, false)).0);
        assert_eq!(judged, Ok(expected), "{name}");
    }
}
