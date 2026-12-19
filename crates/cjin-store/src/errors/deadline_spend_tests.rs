use super::{Deadline, Instant};
use std::time::Duration;

#[test]
fn spend() {
    let start = Instant::now().checked_sub(Duration::from_secs(2)).expect("the clock reaches 2 s back");
    let deadline = Deadline::new(Duration::from_secs(1));
    let clone = deadline.clone();
    clone.spend(start);
    for handle in [&deadline, &clone] {
        assert_eq!(handle.check("x", Instant::now()).unwrap_err().reason,
            "x: the store's reads passed their 1 s budget; the tests it would have answered run fresh");
    }
}
