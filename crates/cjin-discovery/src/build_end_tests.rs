use super::build_end;
use std::time::{Duration, Instant};

#[test]
fn build_end_uses_the_earlier_deadline() {
    let now = Instant::now();
    let build = Duration::from_secs(6);
    let earlier = now + Duration::from_secs(2);
    for (name, within, expected) in [
        ("unbounded", None, now + build),
        ("earlier", Some(earlier), earlier),
        ("later", Some(now + Duration::from_secs(9)), now + build),
    ] {
        assert_eq!(build_end(now, build, within), expected, "{name}");
    }
}
