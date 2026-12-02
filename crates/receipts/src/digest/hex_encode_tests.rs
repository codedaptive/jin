use super::hex_encode;

#[test]
fn bytes_become_two_lowercase_digits_each() {
    assert_eq!(hex_encode(&[0x00, 0x0f, 0xab, 0xff]), "000fabff");
}

#[test]
fn no_bytes_give_empty_text() {
    assert_eq!(hex_encode(&[]), "");
}
