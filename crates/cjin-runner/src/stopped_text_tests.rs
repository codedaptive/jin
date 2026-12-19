// codechi:test zut
use super::stopped_text;
use std::time::Duration;

#[test]
fn bound_or_fault_with_a_longer_limit() {
    let rows = [
        (5, false, "git", "4:x was stopped at the 5 s deadline, with every process it started.\ntool fault: git; slower path: the same command once git answers"),
        (5, true, "build-timeout", "x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none."),
        (360, false, "listing-timeout", "4:x was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: [limits] build = \"12m\" in jin.toml"),
        (5, false, "build-timeout", "4:x was stopped at the 5 s deadline, with every process it started.\ntool fault: build-timeout; slower path: [limits] build = \"1m\" in jin.toml"),
    ];
    for (seconds, bounded, reason, expected) in rows {
        assert_eq!(stopped_text("x", Duration::from_secs(seconds), bounded, reason), expected);
    }
}
