use super::is_token_char;

#[test]
fn letters_digits_and_the_base64_signs_are_token_characters() {
    for c in ['a', 'Z', '0', '9', '+', '/', '_', '=', '-'] {
        assert!(is_token_char(c), "{c:?}");
    }
}

#[test]
fn punctuation_space_and_non_ascii_are_not() {
    for c in ['.', ':', '"', '\'', ',', '(', ' ', '\n', 'é', '…'] {
        assert!(!is_token_char(c), "{c:?}");
    }
}
