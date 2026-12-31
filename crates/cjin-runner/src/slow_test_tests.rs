// codechi:test zut
use super::slow_test;

#[test]
fn slow_test_feedback_at_default_limit() {
    for (took_ms, expected) in [
        (None, "it ran past the 30 s limit on one test and was stopped: the test is slow. Make it faster, or split it; slower path: [limits] test = \"1m\" in jin.toml"),
        (Some(45_000), "it took 45.0 s, past the 30 s limit on one test, though its file's run finished: the test is slow. Make it faster, or split it; slower path: [limits] test = \"1m\" in jin.toml"),
    ] {
        assert_eq!(slow_test(took_ms), expected, "{took_ms:?}");
    }
}
