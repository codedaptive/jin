use super::is_receipt_id;

#[test]
fn is_receipt_id_accepts_sixteen_lowercase_hex_digits_only() {
    let rows = [
        ("lowercase digits and letters", "0123456789abcdef", true),
        ("letters first", "fedcba9876543210", true),
        ("empty", "", false),
        ("15 digits", "0123456789abcde", false),
        ("17 digits", "0123456789abcdef0", false),
        ("uppercase", "ABCDEF0123456789", false),
        ("a letter past f", "0123456789abcdeg", false),
        ("a path", "../escape", false),
        ("a NUL", "0123456789abcde\0", false),
    ];
    for (case, id, expected) in rows {
        assert_eq!(is_receipt_id(id), expected, "{case}");
    }
}
