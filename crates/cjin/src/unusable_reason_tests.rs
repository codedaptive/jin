#[test]
fn unusable_reason() {
    for (error, expected) in [
        ("store unusable for this call: busy", "busy"),
        ("4:save: boom", "save: boom"),
        ("plain", "plain"),
    ] {
        assert_eq!(super::unusable_reason(error), expected, "{error}");
    }
}
