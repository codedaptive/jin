use crate::is_revision_id::is_revision_id;

#[test]
fn unit_a_accepts_only_four_through_sixty_four_ascii_hex_digits() {
    for length in 0..=70 {
        for digit in ['0', '9', 'a', 'f', 'A', 'F'] {
            assert_eq!(is_revision_id(&digit.to_string().repeat(length)), (4..=64).contains(&length), "length {length}, digit {digit}");
        }
    }
}

#[test]
fn unit_a_rejects_non_hex_even_at_valid_lengths() {
    for value in ["abcg", "ABCG", "dead-beef", " abcd", "abcd ", "éabc", "HEAD", "--all", "abcd\n"] {
        assert!(!is_revision_id(value), "{value:?}");
    }
}
