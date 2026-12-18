// codechi:test zut
use crate::CliTing;
use std::time::Duration;

#[test]
fn default_bounds() {
    let ting = CliTing::new("ccting", "/r");
    assert_eq!(ting.ready_bound, Duration::from_secs(10));
    assert_eq!(ting.question_bound, Duration::from_secs(60));
}
