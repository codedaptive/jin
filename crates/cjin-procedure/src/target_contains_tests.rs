#[test]
fn target_membership() {
    let folder = [String::from("pkg")];
    for (built, file, expected) in [
        (Some(true), "other/input.rs", true),
        (Some(false), "pkg/input.rs", false),
        (None, "pkg/input.rs", true),
        (None, "pkg2/input.rs", false),
    ] {
        assert_eq!(super::contains(built, &folder, file), expected, "{built:?} {file}");
    }
}
