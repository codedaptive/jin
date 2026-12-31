// codechi:test zut
use cjin_rows::Reason;
use cjin_runner::{build_limit, past_limit, set_limits, slow_test, stopped_at_bound, stopped_text, test_deadline, test_limit, TestRun};
use std::time::{Duration, Instant};

#[test]
fn configured_limits_apply_once() {
    set_limits(Duration::from_secs(45), Duration::from_secs(1200));
    for (own_ms, outcome, reason, why) in [
        (35_000, "pass", Reason::Reported, ""),
        (50_000, "error", Reason::Limit, "it took 50.0 s, past the 45 s limit on one test, though its file's run finished: the test is slow. Make it faster, or split it; slower path: [limits] test = \"2m\" in jin.toml"),
    ] {
        let mut run = TestRun {
            leftovers: Vec::new(), reason: Some(Reason::Reported), input_gap: 0, outcome: "pass".into(),
            why: String::new(), output: "only_bad".into(), duration_ms: own_ms, rows: Vec::new(), group: None,
            untracked: Vec::new(),
        };
        past_limit(&mut run, own_ms);
        assert_eq!((run.outcome.as_str(), run.reason, run.why.as_str()), (outcome, Some(reason), why), "{own_ms}");
    }
    assert_eq!(test_deadline(), Duration::from_secs(45));
    assert_eq!(test_limit(2), (Duration::from_secs(90), false));
    for (end, expected, bounded) in [
        (None, Duration::from_secs(1200), false),
        (Some(Instant::now() + Duration::from_secs(60)), Duration::from_secs(60), false),
        (Some(Instant::now() + Duration::from_secs(3600)), Duration::from_secs(1200), false),
    ] {
        let (limit, actual_bounded) = build_limit(end);
        assert_eq!(actual_bounded, bounded);
        assert!(limit >= expected.saturating_sub(Duration::from_secs(2)) && limit <= expected + Duration::from_secs(2), "{limit:?} {expected:?}");
    }
    assert_eq!(stopped_text("x", build_limit(None).0, false, "build-timeout"), "4:x was stopped at the 1200 s deadline, with every process it started.\ntool fault: build-timeout; slower path: [limits] build = \"40m\" in jin.toml");
    assert_eq!(slow_test(None), "it ran past the 45 s limit on one test and was stopped: the test is slow. Make it faster, or split it; slower path: [limits] test = \"2m\" in jin.toml");
    assert!(stopped_at_bound("t", Duration::from_secs(1)).contains("up to 45 s"));
    set_limits(Duration::from_secs(1), Duration::from_secs(1));
    assert_eq!(test_deadline(), Duration::from_secs(45));
    assert_eq!(build_limit(None).0, Duration::from_secs(1200));
}
