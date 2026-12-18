use super::{Deadline, Duration, Instant};

#[test]
fn check() {
    for (limit, expected) in [
        (Duration::ZERO, Err("x: the store's reads passed their 0 s budget; the tests it would have answered run fresh".to_owned())),
        (Duration::from_secs(3600), Ok(())),
        (Duration::MAX, Ok(())),
    ] {
        assert_eq!(Deadline::new(limit).check("x", Instant::now()).map_err(|e| e.reason), expected, "{limit:?}");
    }
}

#[test]
fn spend() {
    let hour = Duration::from_secs(3600);
    let Some(start) = Instant::now().checked_sub(hour) else { return };
    let deadline = Deadline::new(hour);
    let clone = deadline.clone();
    clone.spend(start);
    for handle in [&deadline, &clone] {
        assert_eq!(handle.check("x", Instant::now()).unwrap_err().reason,
            "x: the store's reads passed their 3600 s budget; the tests it would have answered run fresh");
    }
}
