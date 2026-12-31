// codechi:test zut
use super::process_start_at;

#[test]
fn zero_has_no_process_start() {
    assert_eq!(process_start_at(0), None);
}
