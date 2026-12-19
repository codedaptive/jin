use super::*;

#[test]
fn verdict_reasons() {
    let cargo = TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "a".into() };
    let pytest = TestKind::Pytest { node: "test_a".into() };
    for (kind, code, signal, output, stopped, stop, expected, reason) in [
        (&cargo, Some(0), None, "test a ... ok\ntest result: ok. 1 passed; 0 failed", false, None, "pass", Reason::Reported),
        (&cargo, Some(0), None, "test a ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored", false, None, "skipped", Reason::Reported),
        (&cargo, Some(101), None, "", false, None, "error", Reason::Exit(101)),
        (&cargo, Some(101), None, "test a ... ok", false, None, "error", Reason::Unclear),
        (&cargo, Some(0), None, "", false, None, "error", Reason::Unclear),
        #[cfg(unix)]
        (&cargo, None, Some(11), "", false, None, "error", Reason::Signal("SIGSEGV".into())),
        (&cargo, None, None, "", true, None, "error", Reason::Limit),
        (&cargo, None, None, "", true, Some(Stop::Bound), "error", Reason::Unclear),
        (&pytest, Some(1), None, "1 failed in 0.1s", false, None, "fail", Reason::Reported),
        (&pytest, Some(0), None, "1 skipped in 0.01s", false, None, "skipped", Reason::Reported),
        (&pytest, Some(1), None, "1 passed in 0.1s", false, None, "error", Reason::Unclear),
        (&pytest, Some(2), None, "", false, None, "error", Reason::Exit(2)),
    ] {
        let case = TestCase { id: "a".into(), runner: "r".into(), kind: kind.clone() };
        let run = Traced { code, signal, output: output.into(), ..Traced::default() };
        let (outcome, _, actual) = verdict(&case, &run, stopped, stop, Duration::from_secs(30));
        assert_eq!((outcome.as_str(), actual), (expected, Some(reason)), "{kind:?} {code:?} {signal:?} {output:?} {stop:?}");
    }
    let case = TestCase { id: "a".into(), runner: "r".into(), kind: cargo };
    for (refused, message) in [(false, cjin_runner::told_to_stop("a")), (true, cjin_runner::refused_by_stop("a"))] {
        let run = Traced { told: true, refused, code: None, ..Default::default() };
        assert_eq!(
            verdict(&case, &run, true, Some(Stop::Bound), Duration::from_secs(30)),
            ("error".into(), message, Some(Reason::Unclear)),
        );
    }
}
