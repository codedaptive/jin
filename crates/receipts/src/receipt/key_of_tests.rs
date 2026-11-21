use crate::key::ReceiptKey;

use super::fixture_receipt::fixture_receipt;
use super::key_of;

#[test]
fn the_key_is_the_code_before_and_the_definition_hash() {
    assert_eq!(key_of(&fixture_receipt()), ReceiptKey { code: "c0de".into(), definition: "ab12".into() });
}

#[test]
fn platform_and_tools_are_not_in_the_key() {
    let mut other = fixture_receipt();
    other.platform = "macos-arm64".into();
    other.tools.insert("cargo".into(), "9.9.9".into());
    other.machine = "elsewhere".into();
    assert_eq!(key_of(&other), key_of(&fixture_receipt()));
}
