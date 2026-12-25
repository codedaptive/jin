// codechi:test zit
use std::time::{Duration, Instant};

#[test]
fn stop_requested_at_records_only_the_first_request() {
    assert_eq!(procio::stop_requested_at(), None);
    let before = Instant::now();
    procio::request_stop();
    let after = Instant::now();
    let first = procio::stop_requested_at().expect("the first request records its instant");
    let slack = Duration::from_millis(100);
    assert!(before - slack <= first && first <= after + slack);
    std::thread::sleep(Duration::from_millis(300));
    let second_at = Instant::now();
    procio::request_stop();
    let again = procio::stop_requested_at().expect("the first request remains recorded");
    assert!(again.max(first) - again.min(first) < slack);
    assert!(again + Duration::from_millis(200) < second_at);
}
