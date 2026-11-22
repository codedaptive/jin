use super::SignatureError;
use crate::entries::EntriesError;

#[test]
fn display_says_what_failed_for_each_variant() {
    let rows = [
        (
            SignatureError::Read(EntriesError::Git("git ls-tree: exit 128".into())),
            "cannot read the trusted keys: git failed: git ls-tree: exit 128",
        ),
        (
            SignatureError::KeyFile { line: 5, why: "Invalid encoding in minisign data".into() },
            "validation/tensile.pub line 5 is not a public key: Invalid encoding in minisign data",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}

#[test]
fn is_a_std_error() {
    let error: Box<dyn std::error::Error> = Box::new(SignatureError::KeyFile { line: 1, why: "x".into() });
    assert_eq!(error.to_string(), "validation/tensile.pub line 1 is not a public key: x");
}
