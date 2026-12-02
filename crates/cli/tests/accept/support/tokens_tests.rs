use super::tokens;

#[test]
fn the_specs_worked_example_rounds_up() {
    assert_eq!(tokens(2_161_007), 540_252);
}

#[test]
fn small_counts_round_half_up() {
    assert_eq!(tokens(0), 0);
    assert_eq!(tokens(1), 0);
    assert_eq!(tokens(2), 1);
    assert_eq!(tokens(4), 1);
    assert_eq!(tokens(6), 2);
    assert_eq!(tokens(9), 2);
}
