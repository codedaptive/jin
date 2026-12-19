// codechi:test zut
use super::measured;

#[test]
fn measured_counts_the_nul_and_pointer() {
    for (bytes, expected) in [(0, 9), (5, 14), (100, 109)] {
        assert_eq!(measured(bytes), expected, "{bytes} bytes");
    }
}
