use super::word_core;

#[test]
fn quotes_and_trailing_punctuation_are_outside_the_core() {
    // `"abc",` : the core is `abc`, bytes 1..4.
    assert_eq!(word_core("\"abc\","), (1, 4));
}

#[test]
fn inner_punctuation_stays_in_the_core() {
    // `(a.b.c).` : the core is `a.b.c`, bytes 1..6.
    assert_eq!(word_core("(a.b.c)."), (1, 6));
}

#[test]
fn a_bare_token_is_its_own_core() {
    assert_eq!(word_core("x_1=="), (0, 5));
}

#[test]
fn a_word_of_punctuation_has_an_empty_core_at_its_end() {
    assert_eq!(word_core("\"...\""), (5, 5));
}
