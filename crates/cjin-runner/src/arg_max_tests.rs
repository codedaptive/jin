// codechi:test zut
use super::arg_max;

#[test]
fn the_platform_limit_is_at_least_the_posix_floor() {
    assert!(arg_max() >= 4096, "{}", arg_max());
}
