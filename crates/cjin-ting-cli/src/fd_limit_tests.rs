// codechi:test zut
use crate::fd_limit::fd_limit;

#[test]
fn bounds_the_descriptor_scan() {
    for (open_max, expected) in [
        (-1, 65_536),
        (0, 65_536),
        (256, 256),
        (10_240, 10_240),
        (1 << 20, 1_048_576),
        (i64::MAX, 1_048_576),
    ] {
        assert_eq!(fd_limit(open_max), expected, "open_max={open_max}");
    }
}
