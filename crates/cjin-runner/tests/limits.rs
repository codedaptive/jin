// codechi:test zut
use cjin_rows::Reason;
use cjin_runner::{past_limit, TestRun};

fn ended(outcome: &str) -> TestRun {
    let clock = std::time::Instant::now();
    TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(),
        leftovers: Vec::new(), reason: None, input_gap: 0, outcome: outcome.into(), why: String::new(), output: "only_bad".into(),
        duration_ms: Some(45_000), file_duration_ms: None, rows: Vec::new(), group: None,
        untracked: Vec::new(), fault: None,
    }
}

#[test]
fn a_slow_test_that_failed_stays_failed_and_one_that_passed_is_its_error() {
    for (outcome, own_ms, expected, reason, why) in [
        ("fail", 45_000, "fail", Reason::Reported, ""),
        ("pass", 45_000, "error", Reason::Limit, "it took 45.0 s, past the 30 s limit on one test, though its file's run finished: the test is slow. Make it faster, or split it; slower path: [limits] test = \"1m\" in jin.toml"),
        ("pass", 35_000, "error", Reason::Limit, "it took 35.0 s, past the 30 s limit on one test, though its file's run finished: the test is slow. Make it faster, or split it; slower path: [limits] test = \"1m\" in jin.toml"),
    ] {
        let mut run = ended(outcome);
        run.reason = Some(Reason::Reported);
        past_limit(&mut run, own_ms);
        assert_eq!((run.outcome.as_str(), run.reason, run.why.as_str(), run.output.as_str()), (expected, Some(reason), why, "only_bad"), "{outcome} {own_ms}");
    }
}
