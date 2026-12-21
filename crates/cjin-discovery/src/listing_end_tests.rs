use super::listing_end;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

#[test]
fn starts_caps_and_reports_listing_end() {
    let now = Instant::now();
    let bound = now + Duration::from_secs(2);
    for (name, build, within, expected) in [
        ("starts", 6, None, now + Duration::from_secs(6)),
        ("caps", 6, Some(bound), bound),
        ("expires", 0, None, now),
    ] {
        let mut ends = BTreeMap::new();
        let build = Duration::from_secs(build);
        assert_eq!(listing_end(&mut ends, "py:root", build, within, now), Ok(expected), "{name}");
        let second = listing_end(&mut ends, "py:root", build, within, now + Duration::from_secs(1));
        if name == "expires" {
            let message = second.expect_err(name);
            assert!(message.starts_with("py:root listing"), "{message}");
            assert_eq!(cjin_cases::ToolFault::from_text(&message).expect(&message).reason, "listing-timeout");
        } else {
            assert_eq!(second, Ok(expected), "{name}");
        }
    }
}
