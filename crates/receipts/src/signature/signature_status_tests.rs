use super::SignatureStatus;

#[test]
fn display_names_each_status() {
    let rows = [
        (SignatureStatus::Valid, "signed"),
        (SignatureStatus::Unsigned, "unsigned"),
        (SignatureStatus::Bad("not UTF-8".into()), "bad signature: not UTF-8"),
        (SignatureStatus::UntrustedKey, "untrusted key"),
    ];
    for (status, expected) in rows {
        assert_eq!(status.to_string(), expected, "{status:?}");
    }
}
