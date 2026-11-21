use super::KeyError;

#[test]
fn display_names_the_value_given() {
    assert_eq!(KeyError::NotHex("xyz".into()).to_string(), "a key part must be non-empty hex, got \"xyz\"");
}
