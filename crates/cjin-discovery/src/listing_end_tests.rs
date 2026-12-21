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
        let mut refused = crate::Refused::default();
        let first = listing_end(&mut ends, "py:root", "py:root/a", build, within, now, &mut refused);
        assert_eq!(first, Some(expected), "{name}");
        let second = listing_end(&mut ends, "py:root", "py:root/b", build, within, now + Duration::from_secs(1), &mut refused);
        if name == "expires" {
            assert_eq!(second, None);
            assert_eq!(refused.failed, ["py:root/b"]);
            assert_eq!(refused.faulted.len(), 1);
            let (source, message) = &refused.faulted[0];
            assert_eq!(source, "py:root/b");
            assert!(message.starts_with("py:root listing"), "{message}");
            assert_eq!(cjin_cases::ToolFault::from_text(message).expect(message).reason, "listing-timeout");
        } else {
            assert_eq!(second, Some(expected), "{name}");
            assert!(refused.failed.is_empty() && refused.faulted.is_empty(), "{name}");
        }
    }
}
