// codechi:test zut
use std::time::{Duration, Instant};

#[test]
fn ting_ask_end_is_the_bound_else_ask_plus_300_s() {
    let before = Instant::now();
    let end = cjin_runner::ting_ask_end();
    let after = Instant::now();
    assert!((before + Duration::from_secs(300)..=after + Duration::from_secs(300)).contains(&end));

    let bound = Instant::now() + Duration::from_secs(7);
    cjin_runner::bound_invocation(bound);
    assert_eq!(cjin_runner::ting_ask_end(), bound);
}
