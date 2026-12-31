use super::no_wrappers::no_wrappers;

#[test]
fn no_wrappers_clears_each_rustc_wrapper_variable() {
    let expected: Vec<(String, String)> = [
        ("RUSTC_WRAPPER", ""),
        ("RUSTC_WORKSPACE_WRAPPER", ""),
        ("CARGO_BUILD_RUSTC_WRAPPER", ""),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    assert_eq!(no_wrappers(), expected);
}
