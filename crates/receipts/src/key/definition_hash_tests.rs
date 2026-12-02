use super::DefinitionHash;

#[test]
fn equal_only_for_the_same_form_and_value() {
    assert_eq!(DefinitionHash::Hex("ab12"), DefinitionHash::Hex("ab12"));
    assert_ne!(DefinitionHash::Hex("ab12"), DefinitionHash::Hex("ab13"));
    assert_ne!(DefinitionHash::Bytes(&[0xab, 0x12]), DefinitionHash::Bytes(&[0xab]));
    assert_ne!(DefinitionHash::Bytes(b"ab12"), DefinitionHash::Hex("ab12"));
}

#[test]
fn a_copy_holds_the_same_borrowed_value() {
    let bytes = [0xab, 0x12];
    let original = DefinitionHash::Bytes(&bytes);
    let copy = original;
    match copy {
        DefinitionHash::Bytes(held) => assert_eq!(held, &[0xab, 0x12]),
        DefinitionHash::Hex(_) => panic!("the copy changed form"),
    }
    assert_eq!(original, DefinitionHash::Bytes(&[0xab, 0x12]));
}
