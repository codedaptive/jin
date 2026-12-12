use super::token_names_holder;

#[test]
fn only_an_existing_token_in_this_store_names_the_holder() {
    let tmp = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let valid = tmp.path().join("42-run-token-ab12");
    let foreign = other.path().join("42-run-token-ab12");
    let wrong_pid = tmp.path().join("43-run-token-ab12");
    let wrong_name = tmp.path().join("42-ab12");
    let missing = tmp.path().join("42-run-token-cd34");
    for path in [&valid, &foreign, &wrong_pid, &wrong_name] {
        std::fs::write(path, "").unwrap();
    }
    for (token, expected) in [
        (Some(&valid), true),
        (Some(&foreign), false),
        (Some(&wrong_pid), false),
        (Some(&missing), false),
        (None, false),
        (Some(&wrong_name), false),
    ] {
        assert_eq!(token_names_holder(42, tmp.path(), token.map(|p| p.as_os_str())), expected, "{token:?}");
    }
}
