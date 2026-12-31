// codechi:test zut
use super::{Deadline, Duration, Instant};

#[test]
fn check() {
    let base = Instant::now();
    let hour = Duration::from_secs(3600);
    for (limit, now, expected) in [
        (Duration::ZERO, base, Err("x: the store's reads passed their 0 s budget".to_owned())),
        (hour, base + hour, Err("x: the store's reads passed their 3600 s budget".to_owned())),
        (hour, base, Ok(())),
        (Duration::MAX, base, Ok(())),
    ] {
        assert_eq!(Deadline::new(limit).check("x", base, now).map_err(|e| e.reason), expected, "{limit:?} {now:?}");
    }
}
