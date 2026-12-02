use super::checkout_build_id;

#[test]
fn recognizes_checkout_build_ids() {
    for (line, expected) in [
        ("ccjin 0.2.0 (build 0123456789abcdef0123456789abcdef01234567)", true),
        ("ccjin 0.2.0 (build 0123456789abcdef0123456789abcdef01234567+abcdef123456)", true),
        ("ccjin 0.2.0 (build src+abcdef123456)", false),
        ("ccjin 0.2.0 (build 0123456789abcdef0123456789abcdef0123456)", false),
        ("ccjin 0.2.0 (build 0123456789ABCDEF0123456789abcdef01234567)", false),
        ("ccjin 0.2.0 (build 0123456789abcdef0123456789abcdef01234567+abcdef12345)", false),
        ("ccjin 0.2.0 (build v0.2.0)", false),
        ("ccjin 0.2.0", false),
    ] {
        assert_eq!(checkout_build_id(line), expected, "{line}");
    }
}
