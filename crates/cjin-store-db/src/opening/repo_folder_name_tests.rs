use super::repo_folder_name::repo_folder_name;

#[test]
fn names_follow_the_platform_and_id_length() {
    let cases = [
        (
            "windows full id",
            "abc123def4567890abcdef1234567890abcdef12",
            true,
            "abc123def456",
        ),
        (
            "non-windows full id",
            "abc123def4567890abcdef1234567890abcdef12",
            false,
            "abc123def4567890abcdef1234567890abcdef12",
        ),
        ("windows twelve characters", "abc123def456", true, "abc123def456"),
        ("windows five characters", "abc12", true, "abc12"),
        ("windows empty id", "", true, ""),
    ];

    for (label, id, windows, expected) in cases {
        assert_eq!(repo_folder_name(id, windows), expected, "{label}");
    }
}
