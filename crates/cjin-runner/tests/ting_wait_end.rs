// codechi:test zit
use std::time::{Duration, Instant};

#[test]
fn ting_wait_end_is_fixed_by_the_first_call() {
    let a = Instant::now();
    let first = cjin_runner::ting_wait_end(Some(a));
    assert_eq!(first, a + Duration::from_secs(300));
    assert_eq!(cjin_runner::ting_wait_end(Some(a + Duration::from_secs(100))), first);
    assert_eq!(cjin_runner::ting_wait_end(None), first);
    cjin_runner::bound_invocation(a + Duration::from_secs(100));
    assert_eq!(cjin_runner::ting_wait_end(None), a + Duration::from_secs(300));
}
