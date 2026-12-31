// codechi:test zut
#[cfg(unix)]
#[test]
fn an_end_seen_after_the_bound_cuts_a_build_and_keeps_an_answer_with_its_fault() {
    use crate::{judged_wait, Judge, ScriptedWait, WaitEnd};
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::{Duration, Instant};

    let passed = Instant::now().checked_sub(Duration::from_secs(1));
    assert!(passed.is_some(), "the clock has no earlier second");
    let ahead = Some(Instant::now() + Duration::from_secs(60));
    let exited = |raw| WaitEnd::Exited(ExitStatus::from_raw(raw));
    let cmd = crate::cmd("x", &[], std::path::Path::new("."), &[]);
    for (name, judge, deadline, raw, expected, cause) in [
        ("an answer that succeeded", Judge::Answer, passed, Some(0), (exited(0), false), None),
        ("an answer that failed", Judge::Answer, passed, Some(256), (exited(256), false), Some("x: x: exited with 1")),
        ("an answer that failed before", Judge::Answer, ahead, Some(256), (exited(256), false), None),
        ("an answer whose wait failed", Judge::Answer, passed, None, (WaitEnd::Deadline, true), None),
        ("a build that succeeded", Judge::Build, passed, Some(0), (WaitEnd::Deadline, true), None),
        ("a build that failed", Judge::Build, passed, Some(256), (WaitEnd::Deadline, true), None),
    ] {
        let answer = raw.map(|raw| Some(ExitStatus::from_raw(raw))).ok_or_else(|| std::io::Error::other("boom"));
        let mut child = ScriptedWait { answers: [answer].into(), ..Default::default() };
        let (end, cut, fault, seen) = judged_wait(judge, deadline, &cmd, || child.wait(None, || (false, false)).0).unwrap();
        assert_eq!((end, cut), expected, "{name}");
        assert_eq!(fault.as_ref().map(|fault| fault.cause.as_str()), cause, "{name}");
        assert!(fault.is_none_or(|fault| fault.met == seen && fault.fault.reason == "tool-failed"), "{name}");
    }
}

#[test]
fn failed_wait_keeps_the_command_and_time() {
    let cmd = crate::cmd("x", &["-V"], std::path::Path::new("."), &[]);
    for judge in [crate::Judge::Answer, crate::Judge::Build] {
        let before = std::time::Instant::now();
        let met = crate::judged_wait(judge, None, &cmd, || Err("boom".into())).unwrap_err();
        assert_eq!(met.cause, "x: x -V: boom", "{judge:?}");
        assert_eq!(met.fault.reason, "tool-failed", "{judge:?}");
        assert!(met.met >= before && met.met <= std::time::Instant::now(), "{judge:?}");
    }
}
