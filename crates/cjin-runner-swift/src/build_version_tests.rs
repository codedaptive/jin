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
    let asked = cjin_runner::cmd("x", &[], std::path::Path::new("."), &[]);
    for (name, raw, expected) in [
        ("an answer that succeeded", 0, (WaitEnd::Exited(ExitStatus::from_raw(0)), false, None)),
        ("an answer that failed", 256, (WaitEnd::Exited(ExitStatus::from_raw(256)), false, Some("tool-failed".to_string()))),
    ] {
        let mut child = ScriptedWait { answers: [Ok(Some(ExitStatus::from_raw(raw)))].into(), ..Default::default() };
        let judged = judged_wait(super::QUESTION_JUDGE, passed, &asked, || child.wait(None, || (false, false)).0)
            .map(|(end, cut, met, seen)| (end, cut, met.map(|met| {
                assert_eq!(met.met, seen, "{name}");
                met.fault.reason
            })));
        assert_eq!(judged, Ok(expected), "{name}");
    }
}
