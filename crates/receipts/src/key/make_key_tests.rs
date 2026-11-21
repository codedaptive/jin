use super::{make_key, DefinitionHash, KeyError, ReceiptKey};

#[test]
fn definition_bytes_are_hex_encoded() {
    let key = make_key("c0de", DefinitionHash::Bytes(&[0xab, 0x01, 0xff])).unwrap();
    assert_eq!(key, ReceiptKey { code: "c0de".into(), definition: "ab01ff".into() });
}

#[test]
fn hex_parts_are_lowercased() {
    let key = make_key("C0DE", DefinitionHash::Hex("AB12")).unwrap();
    assert_eq!(key, ReceiptKey { code: "c0de".into(), definition: "ab12".into() });
}

#[test]
fn bytes_and_the_same_hex_give_the_same_key() {
    assert_eq!(
        make_key("c0de", DefinitionHash::Bytes(&[0xab, 0x12])).unwrap(),
        make_key("c0de", DefinitionHash::Hex("Ab12")).unwrap()
    );
}

#[test]
fn a_part_that_is_not_hex_is_refused() {
    assert_eq!(make_key("c0dz", DefinitionHash::Hex("ab")), Err(KeyError::NotHex("c0dz".into())));
    assert_eq!(make_key("c0de", DefinitionHash::Hex("a b")), Err(KeyError::NotHex("a b".into())));
}

#[test]
fn an_empty_part_is_refused() {
    assert_eq!(make_key("", DefinitionHash::Hex("ab")), Err(KeyError::NotHex(String::new())));
    assert_eq!(make_key("c0de", DefinitionHash::Hex("")), Err(KeyError::NotHex(String::new())));
    assert_eq!(make_key("c0de", DefinitionHash::Bytes(&[])), Err(KeyError::NotHex(String::new())));
}
