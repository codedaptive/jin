// codechi:test zut
use crate::LateFault;
use cjin_cases::ToolFault;
use std::time::{Duration, Instant};

#[test]
fn late_fault() {
    let at = Instant::now();
    let git = LateFault { fault: ToolFault::new("git", "run git"), met: at + Duration::from_millis(5) };
    for (row, reason, ms, expected) in [
        ("same fault and met", "git", 5, true),
        ("different met", "git", 8, false),
        ("different reason", "build", 5, false),
    ] {
        let other = LateFault { fault: ToolFault::new(reason, "run git"), met: at + Duration::from_millis(ms) };
        assert_eq!(git == other, expected, "{row}");
    }
}
