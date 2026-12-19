use super::workspace_key;

#[test]
fn workspace_key_uses_the_first_sixteen_git_blob_digits() {
    for (text, expected) in [("", "e69de29bb2d1d643"), ("apps/service", "a85e753cd142e429")] {
        assert_eq!(workspace_key(text), expected, "{text:?}");
    }
}
