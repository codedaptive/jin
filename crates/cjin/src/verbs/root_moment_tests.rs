// codechi:test zut
use super::root_moment::root_moment;
use cjin_discovery::Refused;
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

#[test]
fn root_moment_uses_temp_or_the_earliest_listed_fault() {
    let early = Instant::now();
    let late = early + Duration::from_secs(1);
    let temp = early + Duration::from_secs(2);
    let refused = Refused {
        temp_met: Some(temp),
        faulted: vec![("py:t".into(), "pytest: pytest list: failed".into())],
        whole: vec![
            "py:a: cargo: cargo list: failed\npytest: pytest list: failed".into(),
            "py:b: incomplete listing".into(),
        ],
        met_faults: vec![
            MetFault::new("cargo", "cargo list", "failed", "tool-failed", late),
            MetFault::new("pytest", "pytest list", "failed", "tool-failed", early),
        ],
        ..Default::default()
    };
    for (source, expected) in [("py:t", Some(temp)), ("py:a", Some(early)), ("py:b", None)] {
        assert_eq!(root_moment(&refused, source), expected, "{source}");
    }
}
