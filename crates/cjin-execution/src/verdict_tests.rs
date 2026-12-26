use super::*;
use cjin_runner::StopKind;

#[test]
fn verdict_reasons() {
    let cargo = TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "a".into() };
    let pytest = TestKind::Pytest { node: "test_a".into() };
    for (kind, code, signal, output, stopped, stop, alone, expected, reason) in [
        (&cargo, Some(0), None, "test a ... ok\ntest result: ok. 1 passed; 0 failed", false, None, true, "pass", Reason::Reported),
        (&cargo, Some(0), None, "test a ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored", false, None, true, "skipped", Reason::Reported),
        (&cargo, Some(101), None, "", false, None, true, "error", Reason::Exit(101)),
        (&cargo, Some(101), None, "test a ... ok", false, None, true, "error", Reason::Unclear),
        (&cargo, Some(0), None, "", false, None, true, "error", Reason::Unclear),
        #[cfg(unix)]
        (&cargo, None, Some(11), "", false, None, true, "error", Reason::Signal("SIGSEGV".into())),
        (&cargo, None, None, "", true, None, true, "error", Reason::Limit),
        (&cargo, None, None, "running 1 test\ntest a ... FAILED\n\nfailures:\n\n---- a stdout ----\nboom\n", true, None, true, "fail", Reason::Reported),
        (&cargo, None, None, "running 1 test\ntest a ... FAILED\n\nfailures:\n\n---- a stdout ----\nboom\n", true, None, false, "error", Reason::Limit),
        (&cargo, None, None, "running 1 test\ntest a ... FAILED\nok\n", true, None, true, "error", Reason::Limit),
        (&pytest, None, None, "running helper\n1 failed in 0.1s", true, None, true, "error", Reason::Limit),
        (&pytest, None, None, "", true, None, true, "error", Reason::Limit),
        (&pytest, None, None, "1 error in 0.1s", true, None, true, "error", Reason::Limit),
        (&cargo, None, None, "", true, Some(Stop::Cut(StopKind::Bound)), true, "error", Reason::Unclear),
        (&pytest, Some(1), None, "1 failed in 0.1s", false, None, true, "fail", Reason::Reported),
        (&pytest, Some(0), None, "1 skipped in 0.01s", false, None, true, "skipped", Reason::Reported),
        (&pytest, Some(1), None, "1 passed in 0.1s", false, None, true, "error", Reason::Unclear),
        (&pytest, Some(2), None, "", false, None, true, "error", Reason::Exit(2)),
    ] {
        let case = TestCase { id: "a".into(), runner: "r".into(), kind: kind.clone() };
        let run = Traced { code, signal, output: output.into(), ..Traced::default() };
        let limit = if stopped && stop.is_none() { 60 } else { 30 };
        let (outcome, why, actual) = verdict(&case, &run, stopped, stop, Duration::from_secs(limit), alone);
        assert_eq!((outcome.as_str(), actual), (expected, Some(reason)), "{kind:?} {code:?} {signal:?} {output:?} {stop:?} {alone}");
        if stopped && stop.is_none() {
            let slow = "it ran past the 30 s limit on one test and was stopped: the test is slow. Make it faster, or split it; slower path: [limits] test = \"1m\" in jin.toml";
            assert_eq!(why, if expected == "error" { slow } else { "" }, "{kind:?} {output:?}");
        }
    }
    let case = TestCase { id: "a".into(), runner: "r".into(), kind: cargo };
    for (refused, kind, message) in [
        (false, StopKind::Ended, cjin_runner::told_to_stop("a")),
        (true, StopKind::Refused, cjin_runner::refused_by_stop("a")),
        (false, StopKind::Bound, cjin_runner::stopped_at_bound("a", Duration::from_secs(30))),
    ] {
        let run = Traced { told: true, refused, code: None, ..Default::default() };
        assert_eq!(
            verdict(&case, &run, true, Some(Stop::Cut(kind)), Duration::from_secs(30), true),
            ("error".into(), message, Some(Reason::Unclear)),
        );
    }
}
