// codechi:test zut
use crate::WatchMode;

#[test]
fn watching_is_off_by_default() {
    assert_eq!(WatchMode::default(), WatchMode::Off);
}
