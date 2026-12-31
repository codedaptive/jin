// codechi:test zut
use super::next_number;

#[test]
fn the_next_store_follows_the_highest_one() {
    let cases: [(&[u32], u32); 5] = [(&[], 1), (&[1], 2), (&[2], 3), (&[1, 2, 3], 4), (&[1, 7], 8)];
    for (line, expected) in cases {
        assert_eq!(next_number(line), expected, "line {line:?}");
    }
}
