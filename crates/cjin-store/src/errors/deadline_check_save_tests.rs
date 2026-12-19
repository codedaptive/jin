use super::Deadline;
use std::time::{Duration, Instant};

#[test]
fn check_save() {
    let hour = Duration::from_secs(3600);
    let Some(hour_ago) = Instant::now().checked_sub(hour) else { return };
    let spent = Deadline::new(hour);
    spent.spend(hour_ago);
    for (deadline, since, expected) in [
        (Deadline::new(Duration::ZERO), Instant::now(),
            Err("x: a save ran past its 0 s bound; the tests it would have answered run fresh".to_owned())),
        (Deadline::new(hour), hour_ago,
            Err("x: a save ran past its 3600 s bound; the tests it would have answered run fresh".to_owned())),
        (Deadline::new(hour), Instant::now(), Ok(())),
        (spent, Instant::now(), Ok(())),
    ] {
        assert_eq!(deadline.check_save("x", since).map_err(|e| e.reason), expected);
    }
}
