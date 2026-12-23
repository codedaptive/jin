// codechi:test zut
use super::Deadline;
use std::time::{Duration, Instant};

#[test]
fn check_save() {
    let hour = Duration::from_secs(3600);
    let base = Instant::now();
    let spent = Deadline::new(hour);
    spent.spend(base, base + hour);
    for (deadline, now, expected) in [
        (Deadline::new(Duration::ZERO), base,
            Err("x: a save ran past its 0 s bound".to_owned())),
        (Deadline::new(hour), base + hour,
            Err("x: a save ran past its 3600 s bound".to_owned())),
        (Deadline::new(hour), base, Ok(())),
        (spent, base, Ok(())),
    ] {
        assert_eq!(deadline.check_save("x", base, now).map_err(|e| e.reason), expected);
    }
}
