use super::tokens_for_chars;

#[test]
fn rounds_the_spec_example_half_up() {
    assert_eq!(tokens_for_chars(2_161_007), 540_252);
}

#[test]
fn a_half_rounds_up() {
    assert_eq!(tokens_for_chars(2), 1);
    assert_eq!(tokens_for_chars(6), 2);
}

#[test]
fn below_a_half_rounds_down() {
    assert_eq!(tokens_for_chars(1), 0);
    assert_eq!(tokens_for_chars(5), 1);
}

#[test]
fn whole_multiples_are_exact() {
    assert_eq!(tokens_for_chars(0), 0);
    assert_eq!(tokens_for_chars(4), 1);
    assert_eq!(tokens_for_chars(400), 100);
}
