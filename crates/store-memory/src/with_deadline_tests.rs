use cjin_store::Deadline;
use std::time::{Duration, Instant};

#[test]
fn with_deadline() {
    let store = crate::Memory::default();
    assert_eq!(store.deadline().check("x", Instant::now()), Ok(()));
    let store = store.with_deadline(Deadline::new(Duration::ZERO));
    assert!(store.deadline().check("x", Instant::now()).is_err());
}
