use super::check_folder_names;

#[test]
fn check_folder_names_are_the_hashed_name_then_a_differing_plain_raw_id() {
    // Off Windows only `/` separates, so `a\b` is one plain name and keeps its raw-id folder.
    let backslash: &[&str] =
        if cfg!(windows) { &["a-b-c62016d0f8ee3333"] } else { &["a-b-c62016d0f8ee3333", r"a\b"] };
    let rows: [(&str, &[&str]); 6] = [
        ("unit", &["unit"]),
        ("Unit", &["unit-4e545960f1bffc13", "Unit"]),
        ("cargo test", &["cargo-test-0031fd18feb55b6b", "cargo test"]),
        ("a/b", &["a-b-c14cddc033f64b9d"]),
        ("..", &["check-5ec1f7e700f37c3d"]),
        (r"a\b", backslash),
    ];
    for (id, want) in rows {
        assert_eq!(check_folder_names(id), want, "{id:?}");
    }
}
