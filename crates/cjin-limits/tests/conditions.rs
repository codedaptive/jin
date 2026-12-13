use cjin_limits::fitting;
#[test]
fn stops_at_first_overflow() {
    assert_eq!(fitting(&[]), 0);
    assert_eq!(fitting(&[0; 61]), 60);
    assert_eq!(fitting(&[100_000, 200_000, 1, 0]), 2);
    assert_eq!(fitting(&[300_001]), 0);
}
