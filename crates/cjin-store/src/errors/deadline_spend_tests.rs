// codechi:test zut
use super::{Deadline, Instant};
use std::time::Duration;

#[test]
fn spend() {
    let base = Instant::now();
    let end = base + Duration::from_secs(2);
    let deadline = Deadline::new(Duration::from_secs(1));
    let clone = deadline.clone();
    clone.spend(base, end);
    for handle in [&deadline, &clone] {
        assert_eq!(handle.check("x", end, end).unwrap_err().reason,
            "x: the store's reads passed their 1 s budget");
    }
}
